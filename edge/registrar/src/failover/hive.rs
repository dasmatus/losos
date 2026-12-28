//! What a box says about its hivemind in a heartbeat, and the thresholds
//! the edge's failover ([`super::Failover`]) holds it to.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The thresholds of the plan in the hivemind design.
#[derive(Debug, Clone, Copy)]
pub enum Limit {
    /// Load per core, in hundredths, above which a box counts as busy.
    BusyLoad,
    /// How long a box must stay busy before its names move.
    BusySeconds,
    /// How long a box must stay calm before its names come back.
    CalmSeconds,
    /// Seconds without a heartbeat after which a box counts as away.
    LateSeconds,
}

impl Limit {
    pub(super) fn value(self) -> u64 {
        match self {
            Self::BusyLoad => 150,
            Self::BusySeconds | Self::LateSeconds => 60,
            Self::CalmSeconds => 300,
        }
    }

    pub(super) fn secs(self) -> Duration {
        Duration::from_secs(self.value())
    }
}

/// What a box says about its hivemind in its heartbeat.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Hive {
    /// Its hivemind key's fingerprint: hex of BLAKE3 over its public key.
    key: String,
    /// Whether it shares its storage, which a standby must.
    #[serde(default)]
    standby: bool,
    /// The keys of the boxes it is paired with.
    #[serde(default)]
    peers: Vec<String>,
}
