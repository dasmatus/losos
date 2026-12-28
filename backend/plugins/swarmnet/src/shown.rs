//! What a box that was asked for its key turned out to be.

use crate::key::Key;
use crate::peers::Peers;
use core::net::{Ipv6Addr, SocketAddr};

/// The answer of one asked box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// This box itself: Docker lists it among the Swarm's boxes too.
    Own,
    /// A box the data path was waiting for, now a peer.
    Peer,
    /// No key, or one that belongs to nobody here.
    Nothing,
}

impl Shown {
    /// Take `key`, shown at `endpoint`, into `peers` if it is one of `wanted`.
    pub fn take(
        key: Option<Key>,
        endpoint: SocketAddr,
        own: Option<Ipv6Addr>,
        wanted: &[Ipv6Addr],
        peers: &mut Peers,
    ) -> Self {
        match key {
            Some(key) if own == Some(key.address()) => Self::Own,
            Some(key) if peers.admit(key, endpoint, wanted) => Self::Peer,
            _ => Self::Nothing,
        }
    }
}

#[cfg(test)]
#[path = "shown_tests.rs"]
mod tests;
