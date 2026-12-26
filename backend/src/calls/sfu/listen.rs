//! Where media arrives: the box's UDP sockets and the link to the edge's
//! relay, all read into one queue.

use super::super::relay;
use super::super::tap::Tap;
use super::socket::{Datagram, Out, Socket};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

#[derive(losos_fields::Fields)]
#[fields(get, take(tap), parts, build)]
pub struct Config {
    server_name: String,
    /// The UDP sockets media arrives on.
    sockets: Vec<Media>,
    /// Media through the edge instead (`relay`), with what the edge hands
    /// down.
    relay: Option<(relay::Link, mpsc::Receiver<relay::Incoming>)>,
    tap: Option<Tap>,
}

/// One UDP socket and the address browsers are told to send to. The two
/// are the same unless something in front forwards the port to the box (a
/// router, or the edge), and then the offered address is that forwarder's.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Media {
    socket: UdpSocket,
    offered: SocketAddr,
}

/// The sockets as the loop writes to them, and the queue they are read into.
#[derive(losos_fields::Fields)]
#[fields(get(sockets, datagrams), take(sockets), parts)]
pub(super) struct Listener {
    sockets: Vec<Socket>,
    datagrams: mpsc::Receiver<Datagram>,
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
        self.sockets
            .push(Socket::new(Out::Udp(socket.clone()), destination));
        let queue = self.queue.clone();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 2000];
            loop {
                match socket.recv_from(&mut buf).await {
                    Ok((len, source)) => {
                        let datagram = Datagram::build()
                            .data(buf[..len].to_vec())
                            .source(source)
                            .destination(destination)
                            .arrived(Instant::now())
                            .done();
                        if queue.send(datagram).await.is_err() {
                            return;
                        }
                    }
                    Err(e) => tracing::debug!("udp recv on {destination}: {e}"),
                }
            }
        });
    }

    /// The next datagram worth reading. Dropping the future loses none.
    pub(super) async fn next(datagrams: &mut mpsc::Receiver<Datagram>) -> Option<Datagram> {
        loop {
            let datagram = datagrams.recv().await?;
            if !datagram.missed() {
                return Some(datagram);
            }
        }
    }

    /// Take what the edge hands down `link` from now on.
    pub(super) fn relay(
        &mut self,
        link: &relay::Link,
        mut incoming: mpsc::Receiver<relay::Incoming>,
    ) {
        let offered = link.addresses().to_vec();
        for (index, addr) in offered.iter().enumerate() {
            self.sockets.push(Socket::new(
                Out::Relay(link.clone(), u8::try_from(index).unwrap_or(u8::MAX)),
                *addr,
            ));
        }
        let queue = self.queue.clone();
        tokio::spawn(async move {
            while let Some(taken) = incoming.recv().await {
                let Some(&destination) = offered.get(usize::from(taken.index())) else {
                    continue;
                };
                let datagram = Datagram::build()
                    .data(taken.packet().clone())
                    .source(taken.peer())
                    .destination(destination)
                    .arrived(Instant::now())
                    .done();
                if queue.send(datagram).await.is_err() {
                    return;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests;
