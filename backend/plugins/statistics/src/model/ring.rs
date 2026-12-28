//! The last hour, a snapshot a minute.

use super::{Snapshot, KEEP};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// One sample a minute, oldest first, at most [`KEEP`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct Ring {
    samples: Vec<Snapshot>,
}

impl Ring {
    pub fn push(&mut self, snap: Snapshot) {
        // A sample from before Traefik's restart is no baseline for one after.
        if let (Some(last), Some(started)) = (self.samples.last(), snap.started) {
            if last.started.is_some_and(|s| s != started) {
                self.samples.clear();
            }
        }
        self.samples.push(snap);
        let extra = self.samples.len().saturating_sub(KEEP);
        self.samples.drain(..extra);
    }
}
