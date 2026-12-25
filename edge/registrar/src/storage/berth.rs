//! Where an order's server is reached: a slot on its box, a port on the edge.

use serde::{Deserialize, Serialize};

use crate::machines::{Place, Places};

/// Numbers the seller's box shares (`modules/docker/storage.nix`).
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
enum Slots {
    /// Slot 0's port on the box: past the machines', and below 32768 for the
    /// reason theirs are.
    FirstPort = 22300,
}

/// One order's place on its box and on the edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(names(value), copy, new)]
#[serde(transparent)]
pub struct Berth(Place);

impl Berth {
    /// How many orders one box can hold: Docker mounts 16 `losos` volumes
    /// per account at a time.
    #[must_use]
    pub fn per_box() -> usize {
        16
    }

    /// The most one order can buy: the largest volume the driver makes.
    #[must_use]
    pub fn most_gib() -> u64 {
        4096
    }

    /// A free berth on `host`, its edge port out of `ports`; `None` when the
    /// box or the edge has none left.
    #[must_use]
    pub fn free(taken: Vec<(String, Self)>, host: &str, ports: (u16, u16)) -> Option<Self> {
        let taken = taken.into_iter().map(|(name, Self(place))| (name, place));
        let places = Places::new(taken.collect());
        places.free(host, 1, ports)?.pop().map(Self)
    }

    /// The port the server takes on its box.
    #[must_use]
    pub fn box_port(self) -> u16 {
        Slots::FirstPort as u16 + self.0.slot()
    }

    /// The tunnel service of this slot on box `host`.
    #[must_use]
    pub fn tunnel_service(self, host: &str) -> String {
        format!("{host}:store-{}", self.0.slot())
    }

    /// Where the edge reaches the server.
    #[must_use]
    pub fn url(self) -> String {
        self.0.url()
    }
}
