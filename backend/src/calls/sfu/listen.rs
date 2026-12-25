//! Where media arrives: the box's UDP sockets and the link to the edge's
//! relay, all read into one queue.

use super::super::relay;
use super::super::tap::Tap;
use super::socket::{Datagram, Out, Socket};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

pub struct Config {
    pub server_name: String,
    /// The UDP sockets media arrives on.
    pub sockets: Vec<Media>,
    /// Media through the edge instead (`relay`), with what the edge hands
    /// down.
    pub relay: Option<(relay::Link, mpsc::Receiver<relay::Incoming>)>,
    pub tap: Option<Tap>,
}

/// One UDP socket and the address browsers are told to send to. The two
/// are the same unless something in front forwards the port to the box (a
/// router, or the edge), and then the offered address is that forwarder's.
pub struct Media {
    pub socket: UdpSocket,
    pub offered: SocketAddr,
}

/// The sockets as the loop writes to them, and the queue they are read into.
pub(super) struct Listener {
    pub(super) sockets: Vec<Socket>,
    pub(super) datagrams: mpsc::Receiver<Datagram>,
    queue: mpsc::Sender<Datagram>,
}

impl Listener {
    pub(super) fn new() -> Self {
        let (queue, datagrams) = mpsc::channel(4096);
        Listener {
            sockets: Vec::new(),
            datagrams,
            queue,
        }
    }

    /// Read `media` from now on.
    pub(super) fn udp(&mut self, media: Media) {
        let socket = Arc::new(media.socket);
        // str0m knows the offered address only, so that is where every
        // datagram on this socket says it arrived.
        let destination = media.offered;
        self.sockets.push(Socket {
            out: Out::Udp(socket.clone()),
            offered: destination,
        });
        let queue = self.queue.clone();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 2000];
            loop {
                match socket.recv_from(&mut buf).await {
                    Ok((len, source)) => {
                        let datagram = Datagram {
                            data: buf[..len].to_vec(),
                            source,
                            destination,
                        };
                        if queue.send(datagram).await.is_err() {
                            return;
                        }
                    }
                    Err(e) => tracing::debug!("udp recv on {destination}: {e}"),
                }
            }
        });
    }

    /// Take what the edge hands down `link` from now on.
    pub(super) fn relay(
        &mut self,
        link: &relay::Link,
        mut incoming: mpsc::Receiver<relay::Incoming>,
    ) {
        let offered = link.addresses().to_vec();
        for (index, addr) in offered.iter().enumerate() {
            self.sockets.push(Socket {
                out: Out::Relay(link.clone(), u8::try_from(index).unwrap_or(u8::MAX)),
                offered: *addr,
            });
        }
        let queue = self.queue.clone();
        tokio::spawn(async move {
            while let Some(taken) = incoming.recv().await {
                let Some(&destination) = offered.get(usize::from(taken.index)) else {
                    continue;
                };
                let datagram = Datagram {
                    data: taken.packet,
                    source: taken.peer,
                    destination,
                };
                if queue.send(datagram).await.is_err() {
                    return;
                }
            }
        });
    }
}
