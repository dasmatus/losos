//! What the registry last said about each hash, for as long as it holds.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    sync::Arc,
};

use crate::artifact::Artifact;

/// An answer the registry gave earlier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known {
    Published(Arc<Artifact>),
    Absent,
}

/// Remembered answers, each with the second it stops counting. Bounded, so
/// a stream of unknown hashes cannot fill a small host's memory.
pub struct Index {
    answers: BTreeMap<String, (Known, u64)>,
    capacity: usize,
}

impl Index {
    #[must_use]
    pub fn new(capacity: usize) -> Index {
        Index {
            answers: BTreeMap::new(),
            capacity: capacity.max(1),
        }
    }

    /// The answer for `hash`, unless there is none or it has expired.
    #[must_use]
    pub fn find(&self, hash: &str, now_secs: u64) -> Option<Known> {
        let (known, expires) = self.answers.get(hash)?;
        (now_secs < *expires).then(|| known.clone())
    }

    /// Remembers `known` for `hash` until `expires`.
    pub fn remember(&mut self, hash: &str, known: Known, now_secs: u64, expires: u64) {
        if self.answers.len() >= self.capacity && !self.answers.contains_key(hash) {
            self.make_room(now_secs);
        }
        self.answers.insert(hash.to_string(), (known, expires));
    }

    /// Drops the answer for `hash`, when the registry contradicts it.
    pub fn forget(&mut self, hash: &str) {
        self.answers.remove(hash);
    }

    /// How many published paths are remembered.
    #[must_use]
    pub fn published(&self) -> usize {
        self.answers
            .values()
            .filter(|(known, _expires)| matches!(known, Known::Published(_)))
            .count()
    }

    /// Expired answers go first, then every miss, then everything.
    fn make_room(&mut self, now_secs: u64) {
        self.answers
            .retain(|_hash, (_known, expires)| now_secs < *expires);
        if self.answers.len() >= self.capacity {
            self.answers
                .retain(|_hash, (known, _expires)| *known != Known::Absent);
        }
        if self.answers.len() >= self.capacity {
            self.answers.clear();
        }
    }
}
