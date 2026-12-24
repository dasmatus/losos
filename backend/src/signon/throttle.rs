//! The counts of wrong tries ([`losos_sign_in_core::throttle`]) behind a
//! lock, so every request of the service shares them.

pub use losos_sign_in_core::throttle::{Key, Regulation};

use losos_sign_in_core::throttle::Throttle as Counts;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Wrong tries and bans, by key.
#[derive(Debug, Default)]
pub struct Throttle {
    counts: Mutex<Counts>,
}

impl Throttle {
    fn counts(&self) -> MutexGuard<'_, Counts> {
        self.counts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether any of `keys` is banned at `now` (seconds).
    #[must_use]
    pub fn banned(&self, keys: &[Key<'_>], now: u64) -> bool {
        self.counts().banned(keys, now)
    }

    /// Count a wrong try against each of `keys`; true when one is now banned.
    pub fn fail(&self, keys: &[Key<'_>], now: u64) -> bool {
        self.counts().fail(keys, now)
    }

    /// A right answer clears what was counted against `key`.
    pub fn succeed(&self, key: Key<'_>) {
        self.counts().succeed(key);
    }
}
