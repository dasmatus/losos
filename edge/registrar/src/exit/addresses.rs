//! Handing out addresses of the exit's network.

use super::Peers;
use std::net::Ipv4Addr;

/// Handing out addresses of the exit's network.
pub struct Addresses;

impl Addresses {
    /// The lowest free address of the subnet, past the edge's own first one.
    #[must_use]
    pub fn allocate(peers: &Peers, (network, prefix): (Ipv4Addr, u8)) -> Option<Ipv4Addr> {
        let base = u32::from(network);
        let size = 1u64 << (32 - u32::from(prefix.min(30)));
        let taken: std::collections::HashSet<Ipv4Addr> =
            peers.values().map(|p| p.address).collect();
        // 0 is the network, 1 the edge, size-1 the broadcast.
        (2..size - 1)
            .filter_map(|i| u32::try_from(i).ok())
            .map(|i| Ipv4Addr::from(base.wrapping_add(i)))
            .find(|a| !taken.contains(a))
    }

    /// `10.153.0.0/16`, with no host bits set.
    pub(crate) fn parse_subnet(subnet: &str) -> Option<(Ipv4Addr, u8)> {
        let (addr, prefix) = subnet.split_once('/')?;
        let addr: Ipv4Addr = addr.parse().ok()?;
        let prefix: u8 = prefix.parse().ok()?;
        if !(8..=30).contains(&prefix) {
            return None;
        }
        let mask = u32::MAX << (32 - prefix);
        (u32::from(addr) & !mask == 0).then_some((addr, prefix))
    }
}
