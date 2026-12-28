//! What a machine order adds to the market's record of an order.

use serde::{Deserialize, Serialize};

use super::Place;

/// What the buyer asked for on a machine order, and what the edge has done
/// about it. Rides on [`crate::market::Order`] as `vm`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(image, name, user_data, halted, places),
    set(created, ran, halted, places),
    edit(places),
    with(image, name, user_data)
)]
pub struct VmOrder {
    /// A catalogue id or one of the buyer's upload ids (`upl_…`).
    image: String,
    /// What the buyer calls it.
    name: String,
    #[serde(default)]
    user_data: Option<String>,
    /// Every replica's Swarm service exists.
    #[serde(default)]
    created: bool,
    /// Every replica has been seen running. Swarm takes a service that can
    /// never start, so `created` alone earns the seller nothing.
    #[serde(default)]
    ran: bool,
    /// Every replica was halted after the order lapsed.
    #[serde(default)]
    halted: bool,
    /// Where each replica is reached, chosen before it is made.
    #[serde(default)]
    places: Vec<Place>,
}

impl VmOrder {
    /// Made as Swarm services. An order from before machines had places was
    /// not: what ran it is gone, so it is made anew or paid back.
    #[must_use]
    pub fn made(&self) -> bool {
        self.created && !self.places.is_empty()
    }

    /// Made and not switched off again.
    #[must_use]
    pub fn running(&self) -> bool {
        self.made() && !self.halted
    }

    /// The buyer got what they paid for: every replica ran.
    #[must_use]
    pub fn delivered(&self) -> bool {
        self.made() && self.ran
    }

    /// Holds its places: from the moment they are written down, which is
    /// before its first replica is made, until every replica is off.
    #[must_use]
    pub fn occupies(&self) -> bool {
        !self.places.is_empty() && !self.halted
    }
}
