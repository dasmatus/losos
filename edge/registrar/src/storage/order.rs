//! What a storage order adds to the market's record of an order.

use serde::{Deserialize, Serialize};

use super::Berth;

/// How far the edge has got with an order's server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Its berth is written down; the service may exist.
    Placed,
    /// The service exists and should run.
    Made,
    /// The order lapsed and the server is off. The volume is kept.
    Stopped,
    /// The service is gone, so the seller's room is free again.
    Removed,
}

/// Rides on [`crate::market::Order`] as `storage`. An order from before
/// storage ran on the Swarm has none, so it is made anew or paid back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(answered), copy(berth), set(stage, answered), build)]
pub struct StorageOrder {
    berth: Berth,
    stage: Stage,
    /// The server has answered through the box's tunnel. Swarm takes a
    /// service that can never start, so only this earns the seller anything.
    #[serde(default)]
    answered: bool,
}

impl StorageOrder {
    /// The service should be up.
    #[must_use]
    pub fn runs(&self) -> bool {
        self.stage == Stage::Made
    }

    /// Holds its berth: from the moment it is written down until its server
    /// is off.
    #[must_use]
    pub fn occupies(&self) -> bool {
        matches!(self.stage, Stage::Placed | Stage::Made)
    }

    /// The seller's room is still taken, by the volume at least.
    #[must_use]
    pub fn holds_room(&self) -> bool {
        self.stage != Stage::Removed
    }
}
