//! Guessing a password slows down: three wrong tries ban the address they
//! came from, thirty ban the name, so one address cannot lock a person out.
//! A browser the person used before ([`super::known_browsers`]), and whoever
//! is past the password, have counts of their own. In memory only.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The regulation's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Regulation {
    /// Wrong tries that start a ban.
    Retries,
    /// Wrong tries at one name, from anywhere, that start a ban.
    NameRetries,
    /// Seconds within which those tries count.
    FindTime,
    /// Seconds a ban lasts.
    BanTime,
    /// Keys kept at most.
    Entries,
}

impl Regulation {
    /// The number.
    #[must_use]
    pub fn value(self) -> u64 {
        match self {
            Self::Retries => 3,
            Self::NameRetries => 30,
            Self::FindTime => 120,
            Self::BanTime => 300,
            Self::Entries => 4_096,
        }
    }
}

/// What a guess is counted against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key<'a> {
    /// A sign-in name, over every browser and address not known for it.
    Name(&'a str),
    /// The address the request came from.
    Address(&'a str),
    /// A browser the person signed in with before, by its cookie's digest.
    Browser(&'a str),
    /// A person whose password was given already: their second step, and
    /// their password asked for again.
    Inside(&'a str),
}

impl Key<'_> {
    /// The key as it is kept: a digest, so a long name takes no more room.
    fn digest(self) -> [u8; 32] {
        let text = match self {
            Self::Name(name) => format!("name:{name}"),
            Self::Address(address) => format!("addr:{address}"),
            Self::Browser(digest) => format!("browser:{digest}"),
            Self::Inside(name) => format!("inside:{name}"),
        };
        let mut kept = [0; 32];
        kept.copy_from_slice(ring::digest::digest(&ring::digest::SHA256, text.as_bytes()).as_ref());
        kept
    }

    fn retries(self) -> u64 {
        match self {
            Self::Name(_) => Regulation::NameRetries.value(),
            Self::Address(_) | Self::Browser(_) | Self::Inside(_) => Regulation::Retries.value(),
        }
    }
}

#[derive(Debug, Default)]
struct Record {
    fails: Vec<u64>,
    until: u64,
}

impl Record {
    fn stale(&self, now: u64) -> bool {
        self.until <= now
            && self
                .fails
                .iter()
                .all(|t| now.saturating_sub(*t) >= Regulation::FindTime.value())
    }
}

/// Wrong tries and bans, by key.
#[derive(Debug, Default)]
pub struct Throttle {
    records: Mutex<HashMap<[u8; 32], Record>>,
}

impl Throttle {
    fn records(&self) -> MutexGuard<'_, HashMap<[u8; 32], Record>> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether any of `keys` is banned at `now` (seconds).
    #[must_use]
    pub fn banned(&self, keys: &[Key<'_>], now: u64) -> bool {
        let records = self.records();
        keys.iter()
            .any(|key| records.get(&key.digest()).is_some_and(|r| r.until > now))
    }

    /// Room for one more record: the stale ones go, then, if that was not
    /// enough, the one that matters least, a ban last.
    fn make_room(records: &mut HashMap<[u8; 32], Record>, now: u64) {
        let full = |count: usize| count as u64 >= Regulation::Entries.value();
        if full(records.len()) {
            records.retain(|_, record| !record.stale(now));
        }
        if full(records.len()) {
            let least = records
                .iter()
                .min_by_key(|(_, record)| (record.until, record.fails.last().copied()))
                .map(|(key, _)| *key);
            if let Some(key) = least {
                records.remove(&key);
            }
        }
    }

    /// Count a wrong try against each of `keys`; true when one is now banned.
    pub fn fail(&self, keys: &[Key<'_>], now: u64) -> bool {
        let mut records = self.records();
        let mut banned = false;
        for key in keys {
            let digest = key.digest();
            if !records.contains_key(&digest) {
                Self::make_room(&mut records, now);
            }
            let record = records.entry(digest).or_default();
            record
                .fails
                .retain(|t| now.saturating_sub(*t) < Regulation::FindTime.value());
            record.fails.push(now);
            if record.fails.len() as u64 >= key.retries() {
                record.until = now + Regulation::BanTime.value();
                record.fails.clear();
                banned = true;
            }
        }
        banned
    }

    /// A right answer clears what was counted against `key`.
    pub fn succeed(&self, key: Key<'_>) {
        self.records().remove(&key.digest());
    }

    /// How many keys are kept.
    #[cfg(test)]
    pub(super) fn kept(&self) -> usize {
        self.records().len()
    }
}
