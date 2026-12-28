//! Where the loop's packets come from and go to: a UDP socket of the box, or
//! the link to the edge's relay.

use super::super::relay;
use losos_calls_core::late::Late;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::net::UdpSocket;

/// Where str0m's answers from one offered address go out.
#[derive(Clone)]
pub(super) enum Out {
    Udp(Arc<UdpSocket>),
    /// The edge's address with this index on the relay link.
    Relay(relay::Link, u8),
}

#[derive(Clone, losos_fields::Fields)]
#[fields(copy(offered), new)]
pub(super) struct Socket {
    out: Out,
    offered: SocketAddr,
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

#[derive(losos_fields::Fields)]
#[fields(get(data), copy(source, destination), build)]
pub(super) struct Datagram {
    data: Vec<u8>,
    source: SocketAddr,
    destination: SocketAddr,
    /// When it was read off the network.
    arrived: Instant,
}

impl Datagram {
    /// Whether it waited until nobody can use it.
    pub(super) fn missed(&self) -> bool {
        Late::missed(&self.data, self.arrived.elapsed())
    }
}
