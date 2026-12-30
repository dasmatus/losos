//! Where the gate looks a host's addresses up. The app hands it a lookup
//! that finds a box on the network by itself, because a computer's own
//! resolver may know no `.local` name.

use std::io;
use std::net::{SocketAddr, ToSocketAddrs};

/// A lookup of host names. It may block; the gate calls it off its loop.
pub trait Names: Send + Sync {
    /// The addresses of `host`, each with `port`, best first.
    /// # Errors
    /// When nobody knows the name.
    fn addresses(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>>;
}

/// The computer's own resolver.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemNames;

impl Names for SystemNames {
    fn addresses(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        (host, port).to_socket_addrs().map(Iterator::collect)
    }
}
