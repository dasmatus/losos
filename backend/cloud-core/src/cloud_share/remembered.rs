//! The names and passwords that checked out a short while ago, by their
//! SHA-256. A moment is whatever the caller's clock gives.

use alloc::collections::BTreeMap;
use core::time::Duration;

/// The digest of a name, a password and the stored hash they matched.
type Fingerprint = [u8; 32];

/// What checked out, and when.
#[derive(Debug)]
pub struct Remembered<Moment> {
    at: BTreeMap<Fingerprint, Moment>,
}

impl<Moment> Default for Remembered<Moment> {
    fn default() -> Self {
        Remembered {
            at: BTreeMap::new(),
        }
    }
}

impl<Moment: Copy + Ord> Remembered<Moment> {
    /// How long a name and password that checked out are taken on trust.
    #[must_use]
    pub const fn lifetime() -> Duration {
        Duration::from_mins(5)
    }

    /// Whether `key` checked out within the lifetime; `age` says how long
    /// ago a moment was.
    pub fn recall(&mut self, key: &Fingerprint, age: impl Fn(Moment) -> Duration) -> bool {
        match self.at.get(key) {
            Some(at) if age(*at) < Self::lifetime() => true,
            Some(_) => {
                self.at.remove(key);
                false
            }
            None => false,
        }
    }

    /// Remember that `key` checked out at `now`. At most 256 are kept; past
    /// that the oldest goes.
    pub fn remember(&mut self, key: Fingerprint, now: Moment, age: impl Fn(Moment) -> Duration) {
        self.at.retain(|_, at| age(*at) < Self::lifetime());
        if self.at.len() >= 256 {
            let oldest = self.at.iter().min_by_key(|(_, at)| **at);
            if let Some(oldest) = oldest.map(|(key, _)| *key) {
                self.at.remove(&oldest);
            }
        }
        self.at.insert(key, now);
    }
}
