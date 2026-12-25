//! Where a replica is reached: a slot on its host, a port on the edge.

use serde::{Deserialize, Serialize};

/// Numbers the hosting box shares (`modules/proxy.nix` carries each slot).
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
enum Slots {
    /// How many machines one box can host.
    PerBox = 16,
    /// Slot 0's port on the box. Below 32768: pasta, which brings the
    /// machine's port out of docker-mesh, leaves the ephemeral range alone.
    FirstPort = 22200,
}

/// One replica's place, kept with its order from before it is made until
/// its month runs out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct Place {
    /// The slot on the hosting box.
    slot: u16,
    /// The edge's loopback port of that slot's tunnel service.
    edge_port: u16,
}

impl Place {
    /// How many machines one box can host at once.
    #[must_use]
    pub fn per_box() -> u64 {
        u64::from(Slots::PerBox as u16)
    }

    /// The port the machine takes on its box.
    #[must_use]
    pub fn box_port(self) -> u16 {
        Slots::FirstPort as u16 + self.slot
    }

    /// The tunnel service of this slot on box `host`.
    #[must_use]
    pub fn tunnel_service(self, host: &str) -> String {
        format!("{host}:vm-{}", self.slot)
    }

    /// Where Traefik reaches the machine.
    #[must_use]
    pub fn url(self) -> String {
        format!("http://127.0.0.1:{}", self.edge_port)
    }
}

/// The places in use, to find free ones from.
#[derive(Debug, Default, losos_fields::Fields)]
#[fields(edit, new)]
pub struct Places {
    /// `(box, place)` of every machine that is not switched off.
    taken: Vec<(String, Place)>,
}

impl Places {
    /// `count` free places on `host`, edge ports out of `ports`; `None`
    /// when the box or the edge has too few left.
    #[must_use]
    pub fn free(&self, host: &str, count: u64, ports: (u16, u16)) -> Option<Vec<Place>> {
        let used = |slot| {
            let mut here = self.taken.iter().filter(|(name, _)| name == host);
            here.any(|(_, place)| place.slot == slot)
        };
        let busy = |port| self.taken.iter().any(|(_, place)| place.edge_port == port);
        let slots = (0..Slots::PerBox as u16).filter(|slot| !used(*slot));
        let edge_ports = (ports.0..=ports.1).filter(|port| !busy(*port));
        let count = usize::try_from(count).ok()?;
        let places: Vec<Place> = slots
            .zip(edge_ports)
            .take(count)
            .map(|(slot, edge_port)| Place { slot, edge_port })
            .collect();
        (places.len() == count).then_some(places)
    }
}
