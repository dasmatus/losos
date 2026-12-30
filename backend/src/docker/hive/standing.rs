//! What `losos-swarm-gateway` (modules/docker/gateway-join.nix) found out
//! about an edge gateway's Swarm, and how long this lososd has waited for it.

use super::super::Gateway;
use std::path::PathBuf;

/// Where the answer is written, on a box that may join a gateway's Swarm.
pub(super) struct Standing {
    file: Option<PathBuf>,
    since: i64,
}

impl Standing {
    pub(super) fn from_env(now: i64) -> Self {
        Self {
            file: std::env::var_os("LOSOS_SWARM_GATEWAY_FILE").map(PathBuf::from),
            since: now,
        }
    }

    /// Whether a gateway's Swarm takes this box in, as last written.
    pub(super) fn gateway(&self, now: i64) -> Gateway {
        self.file.as_ref().map_or(Gateway::Nowhere, |file| {
            let text = std::fs::read_to_string(file).ok();
            Gateway::read(text.as_deref(), now - self.since)
        })
    }
}
