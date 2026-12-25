//! Whose turn it is to be asked for a key.

use alloc::vec::Vec;
use core::net::IpAddr;

/// The Swarm's boxes in the order one pass asks them.
#[derive(losos_fields::Fields)]
#[fields(names(hosts), get)]
pub struct Turn(Vec<IpAddr>);

impl Turn {
    /// `boxes`, sorted, from the one after `last`, which failed the pass
    /// before. Boxes that never show a key so can't keep the rest waiting.
    #[must_use]
    pub fn after(last: Option<IpAddr>, boxes: &[IpAddr]) -> Self {
        let mut order = boxes.to_vec();
        if let Some(last) = last {
            order.rotate_left(boxes.partition_point(|address| *address <= last));
        }
        Self(order)
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;
