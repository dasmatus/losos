//! Where the loop's packets come from and go to: a UDP socket of the box, or
//! the link to the edge's relay.

use super::super::relay;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;

/// Where str0m's answers from one offered address go out.
#[derive(Clone)]
pub(super) enum Out {
    Udp(Arc<UdpSocket>),
    /// The edge's address with this index on the relay link.
    Relay(relay::Link, u8),
}

#[derive(Clone)]
pub(super) struct Socket {
    pub(super) out: Out,
    pub(super) offered: SocketAddr,
}

impl Socket {
    /// A full send buffer drops the datagram, as the network would.
    pub(super) fn send(&self, packet: &[u8], to: SocketAddr) {
        match &self.out {
            Out::Udp(socket) => {
                let _ = socket.try_send_to(packet, to);
            }
            Out::Relay(link, index) => link.send(*index, to, packet),
        }
    }
}

pub(super) struct Datagram {
    pub(super) data: Vec<u8>,
    pub(super) source: SocketAddr,
    pub(super) destination: SocketAddr,
}
