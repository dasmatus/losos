//! Failed pulls per hash, with the cooldown that refuses retries.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
};

/// Strikes per hash: (failed pulls, epoch seconds of the last strike).
pub struct Failures {
    strikes: BTreeMap<String, (u32, u64)>,
}

impl Failures {
    #[must_use]
    pub fn new() -> Failures {
        Failures {
            strikes: BTreeMap::new(),
        }
    }

    /// Records one failed pull for `hash` at `now_secs`.
    pub fn record(&mut self, hash: &str, now_secs: u64) {
        let entry = self
            .strikes
            .entry(hash.to_string())
            .or_insert((0, now_secs));
        entry.0 = entry.0.saturating_add(1);
        entry.1 = now_secs;
    }

    /// Forgets `hash`'s strikes, after a pull lands.
    pub fn clear(&mut self, hash: &str) {
        self.strikes.remove(hash);
    }

    /// Whether `hash` is refused now. An expired cooldown restarts its
    /// timer and admits one fresh attempt.
    #[must_use]
    pub fn refuse(&mut self, hash: &str, now_secs: u64, limit: u32, cooldown_secs: u64) -> bool {
        let Some(entry) = self.strikes.get_mut(hash) else {
            return false;
        };
        if entry.0 < limit {
            return false;
        }
        if now_secs.saturating_sub(entry.1) < cooldown_secs {
            return true;
        }
        entry.1 = now_secs;
        false
    }
}

impl Default for Failures {
    fn default() -> Failures {
        Failures::new()
    }
}
