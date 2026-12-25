//! How the edge reaches the storage its market sold.

use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::time::timeout;

/// The edge's own ends of the way to every order's server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(copy, set, new)]
pub struct Links {
    /// The edge's loopback ports, one per order ([`super::Berth`]).
    ports: (u16, u16),
    /// Where this edge's tunnel server takes the boxes' links.
    tunnel: SocketAddr,
}

impl Links {
    /// Whether the tunnel server is there at all.
    pub(crate) async fn is_tunnel_up(&self) -> bool {
        let asked = timeout(Duration::from_secs(3), TcpStream::connect(self.tunnel));
        matches!(asked.await, Ok(Ok(_)))
    }
}

impl Default for Links {
    fn default() -> Self {
        Self {
            ports: (25000, 25999),
            tunnel: SocketAddr::from(([127, 0, 0, 1], 2333)),
        }
    }
}
