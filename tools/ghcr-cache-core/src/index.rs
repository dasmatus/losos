//! Answers remembered per store hash, for as long as each of them holds.

use alloc::{collections::BTreeMap, vec::Vec};

struct Remembered<Answer> {
    answer: Answer,
    expires: u64,
}

/// A bounded memory: a stream of unknown hashes cannot fill a small host.
/// Times are seconds on any clock that only moves forward.
pub struct Index<Answer> {
    answers: BTreeMap<[u8; 32], Remembered<Answer>>,
    capacity: usize,
}

impl<Answer: Clone> Index<Answer> {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Index {
            answers: BTreeMap::new(),
            capacity: capacity.max(1),
        }
    }

    /// The answer for `hash`, unless there is none or it has expired.
    #[must_use]
    pub fn find(&self, hash: &str, now: u64) -> Option<Answer> {
        let known = self.answers.get(&Self::key(hash)?)?;
        (now < known.expires).then(|| known.answer.clone())
    }

    /// Remembers `answer` for `hash` until `expires`. A value that is no
    /// store hash is not remembered.
    pub fn remember(&mut self, hash: &str, answer: Answer, now: u64, expires: u64) {
        let Some(key) = Self::key(hash) else {
            return;
        };
        if self.answers.len() >= self.capacity && !self.answers.contains_key(&key) {
            self.make_room(now);
        }
        self.answers.insert(key, Remembered { answer, expires });
    }

    /// Drops the answer for `hash`, when the registry contradicts it.
    pub fn forget(&mut self, hash: &str) {
        if let Some(key) = Self::key(hash) {
            self.answers.remove(&key);
        }
    }

    /// How many remembered answers `wanted` holds for.
    pub fn count(&self, wanted: impl Fn(&Answer) -> bool) -> usize {
        self.answers
            .values()
            .filter(|known| wanted(&known.answer))
            .count()
    }

    /// Drops what has expired, and then the half that expires soonest.
    fn make_room(&mut self, now: u64) {
        self.answers.retain(|_hash, known| now < known.expires);
        if self.answers.len() < self.capacity {
            return;
        }
        let mut soonest: Vec<(u64, [u8; 32])> = self
            .answers
            .iter()
            .map(|(hash, known)| (known.expires, *hash))
            .collect();
        soonest.sort_unstable();
        for (_expires, hash) in soonest.iter().take(self.capacity.div_ceil(2)) {
            self.answers.remove(hash);
        }
    }

    fn key(hash: &str) -> Option<[u8; 32]> {
        hash.as_bytes().try_into().ok()
    }
}
