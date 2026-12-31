//! The networks a DISCOVER goes to. A packet to 255.255.255.255 leaves on the
//! default route alone, and an edge can have its boxes on another card.

use alloc::vec::Vec;
use core::net::Ipv4Addr;

/// The broadcast address of each private network an edge is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Networks(Vec<Ipv4Addr>);

impl Networks {
    /// Read the kernel's table (`/proc/net/route`). `is_card` says whether an
    /// interface is a real one, not a container's bridge or a tunnel.
    #[must_use]
    pub fn read(table: &str, is_card: impl Fn(&str) -> bool) -> Self {
        let mut found = Vec::new();
        for line in table.lines().skip(1) {
            let Some((card, broadcast)) = Self::line(line) else {
                continue;
            };
            if is_card(card) && !found.contains(&broadcast) {
                found.push(broadcast);
            }
        }
        Self(found)
    }

    /// The broadcast addresses, or the one of the whole network when none was
    /// found.
    #[must_use]
    pub fn broadcasts(self) -> Vec<Ipv4Addr> {
        if self.0.is_empty() {
            return [Ipv4Addr::BROADCAST].into();
        }
        self.0
    }

    /// A route straight to a private network, not through a router.
    fn line(line: &str) -> Option<(&str, Ipv4Addr)> {
        let mut fields = line.split_whitespace();
        let card = fields.next()?;
        let network = Self::address(fields.next()?)?;
        let router = Self::address(fields.next()?)?;
        let mask = Self::address(fields.nth(4)?)?;
        let narrow = mask.to_bits().count_ones();
        let direct = router.is_unspecified() && (8..=30).contains(&narrow);
        (direct && network.is_private()).then(|| (card, network | !mask))
    }

    /// The kernel writes an address as a number in its own byte order.
    fn address(hex: &str) -> Option<Ipv4Addr> {
        let number = u32::from_str_radix(hex, 16).ok()?;
        Some(Ipv4Addr::from(number.to_ne_bytes()))
    }
}

#[cfg(test)]
mod tests;
