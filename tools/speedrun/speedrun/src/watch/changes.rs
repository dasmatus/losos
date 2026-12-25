//! The watcher's record: which path changed at which event count, and
//! from which count on everything must be walked again.

use super::{Token, WatchAnswer};
use std::collections::{BTreeMap, HashSet};

/// Past this many remembered paths the record starts over with a full walk.
#[derive(Clone, Copy)]
pub(crate) enum RecordLimit {
    Paths = 200_000,
}

#[derive(losos_fields::Fields)]
#[fields(get(cookies, cookie_count), edit(cookies, cookie_count))]
pub(crate) struct Changes {
    epoch: u64,
    seq: u64,
    /// A token older than this lost events: its holder walks everything.
    full_since: u64,
    paths: BTreeMap<String, u64>,
    cookies: HashSet<String>,
    /// Cookies written so far, which names the next one.
    cookie_count: u64,
}

impl Changes {
    pub(crate) fn new() -> Self {
        use std::hash::BuildHasher as _;
        let epoch = std::hash::RandomState::new().hash_one(std::process::id());
        Changes {
            epoch,
            seq: 1,
            full_since: 1,
            paths: BTreeMap::new(),
            cookies: HashSet::new(),
            cookie_count: 0,
        }
    }

    /// One path changed.
    pub(crate) fn note(&mut self, rel: String) {
        self.seq += 1;
        if self.paths.len() >= RecordLimit::Paths as usize {
            self.lost();
            return;
        }
        self.paths.insert(rel, self.seq);
    }

    /// Events were lost (a queue overflow, a watch that could not be set):
    /// every token before now walks everything.
    pub(crate) fn lost(&mut self) {
        self.seq += 1;
        self.full_since = self.seq;
        self.paths.clear();
    }

    /// What changed since `since`, as of now.
    pub(crate) fn answer(&self, since: Option<Token>) -> WatchAnswer {
        let now = Token::new(self.epoch, self.seq);
        match since {
            Some(t)
                if t.epoch() == self.epoch && t.seq() >= self.full_since && t.seq() <= self.seq =>
            {
                let paths = self
                    .paths
                    .iter()
                    .filter(|(_, &seq)| seq > t.seq())
                    .map(|(p, _)| p.clone())
                    .collect();
                WatchAnswer::Changes(now, paths)
            }
            _ => WatchAnswer::Full(now),
        }
    }
}
