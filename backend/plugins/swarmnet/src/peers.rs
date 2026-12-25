//! The boxes the encrypted data path reaches.

use crate::key::Key;
use alloc::{string::String, vec::Vec};
use core::fmt::Write;
use core::net::{IpAddr, Ipv6Addr, SocketAddr};

/// A box of the Swarm: its key and where it is on the LAN.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(copy)]
pub struct Peer {
    key: Key,
    endpoint: SocketAddr,
}

/// The peers file: one `<key> <address> <endpoint>` line for each box.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(list), get)]
pub struct Peers(Vec<Peer>);

impl Peers {
    /// Read the file back; a line that does not hold together is dropped.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        Self(
            text.lines()
                .filter_map(|line| {
                    let mut words = line.split_whitespace();
                    let key = Key::parse(words.next()?)?;
                    let endpoint = words.nth(1)?.parse().ok()?;
                    Some(Peer { key, endpoint })
                })
                .collect(),
        )
    }

    #[must_use]
    pub fn render(&self) -> String {
        self.0.iter().fold(String::new(), |mut text, peer| {
            let (key, address) = (peer.key.text(), peer.key.address());
            let _ = writeln!(text, "{key} {address} {}", peer.endpoint);
            text
        })
    }

    /// The peers Docker still sends to: `wanted` holds the addresses Swarm
    /// gave its data path, `boxes` where its boxes are now.
    #[must_use]
    pub fn kept(self, wanted: &[Ipv6Addr], boxes: &[IpAddr]) -> Self {
        Self(
            self.0
                .into_iter()
                .filter(|peer| {
                    wanted.contains(&peer.key.address()) && boxes.contains(&peer.endpoint.ip())
                })
                .collect(),
        )
    }

    /// The addresses in `wanted` no peer here answers for.
    #[must_use]
    pub fn missing(&self, wanted: &[Ipv6Addr]) -> Vec<Ipv6Addr> {
        wanted
            .iter()
            .filter(|address| !self.0.iter().any(|peer| peer.key.address() == **address))
            .copied()
            .collect()
    }

    /// Take `key`, which the box at `endpoint` says is its own, if it is
    /// the key of an address in `wanted` nobody else here has.
    pub fn admit(&mut self, key: Key, endpoint: SocketAddr, wanted: &[Ipv6Addr]) -> bool {
        let fits = self.missing(wanted).contains(&key.address());
        if fits {
            self.0.push(Peer { key, endpoint });
        }
        fits
    }
}

#[cfg(test)]
#[path = "peers_tests.rs"]
mod tests;
