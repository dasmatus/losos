//! What this daemon's own environment and files say about edges.

use crate::edge::{Bans, EdgePath, Edgeless, Ledger};
use std::path::Path;

/// The box lososd runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThisBox;

impl ThisBox {
    /// Whether it is edgeless. Such a box looks for no edge at all: no
    /// registrar probe, no LAN browse, no path files.
    #[must_use]
    pub fn edgeless() -> bool {
        Edgeless::says(std::env::var(Edgeless::Variable.as_str()).ok().as_deref())
    }

    /// [`Ledger::banning_held`] on the ledger as last written to `file`: a
    /// scan holds the one in memory for as long as it probes.
    #[must_use]
    pub(crate) fn bans(file: &Path, bans: Bans, hold: Option<&EdgePath>) -> Bans {
        std::fs::read(file)
            .ok()
            .and_then(|text| serde_json::from_slice::<Ledger>(&text).ok())
            .unwrap_or_default()
            .banning_held(bans, hold)
    }
}
