//! Guessing a password slows down: three wrong tries within two minutes
//! ban that name, and separately that address, for five minutes. Authelia's
//! default regulation, kept so nothing changes for a person at the switch.
//!
//! In memory only: a restart forgets the bans, as Authelia's did.

use std::collections::HashMap;
use std::sync::Mutex;

/// The regulation's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Regulation {
    /// Wrong tries that start a ban.
    Retries,
    /// Seconds within which those tries count.
    FindTime,
    /// Seconds a ban lasts.
    BanTime,
    /// Keys kept before stale ones are swept.
    Entries,
}

impl Regulation {
    /// The number.
    #[must_use]
    pub fn value(self) -> u64 {
        match self {
            Self::Retries => 3,
            Self::FindTime => 120,
            Self::BanTime => 300,
            Self::Entries => 4_096,
        }
    }
}

/// What a guess is counted against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key<'a> {
    /// A sign-in name.
    Name(&'a str),
    /// The address the request came from.
    Address(&'a str),
}

impl Key<'_> {
    fn text(self) -> String {
        match self {
            Self::Name(name) => format!("name:{name}"),
            Self::Address(addr) => format!("addr:{addr}"),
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
    records: Mutex<HashMap<String, Record>>,
}

impl Throttle {
    /// Whether any of `keys` is banned at `now` (seconds).
    #[must_use]
    pub fn banned(&self, keys: &[Key<'_>], now: u64) -> bool {
        let records = self
            .records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        keys.iter()
            .any(|key| records.get(&key.text()).is_some_and(|r| r.until > now))
    }

    /// Count a wrong try against each of `keys`; true when one is now banned.
    pub fn fail(&self, keys: &[Key<'_>], now: u64) -> bool {
        let mut records = self
            .records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if records.len() >= usize::try_from(Regulation::Entries.value()).unwrap_or(usize::MAX) {
            records.retain(|_, r| !r.stale(now));
        }
        let mut banned = false;
        for key in keys {
            let record = records.entry(key.text()).or_default();
            record
                .fails
                .retain(|t| now.saturating_sub(*t) < Regulation::FindTime.value());
            record.fails.push(now);
            if record.fails.len() as u64 >= Regulation::Retries.value() {
                record.until = now + Regulation::BanTime.value();
                record.fails.clear();
                banned = true;
            }
        }
        banned
    }

    /// A right password clears the name's count, not the address's.
    pub fn succeed(&self, name: &str) {
        let mut records = self
            .records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        records.remove(&Key::Name(name).text());
    }
}

#[cfg(test)]
mod tests {
    use super::{Key, Throttle};

    #[test]
    fn three_wrong_tries_ban_for_five_minutes() {
        let t = Throttle::default();
        let keys = [Key::Name("eva"), Key::Address("192.0.2.1")];
        assert!(!t.fail(&keys, 100));
        assert!(!t.fail(&keys, 110));
        assert!(t.fail(&keys, 120));
        assert!(t.banned(&[Key::Name("eva")], 419));
        assert!(t.banned(&[Key::Address("192.0.2.1")], 419));
        assert!(!t.banned(&keys, 420));
    }

    #[test]
    fn tries_older_than_two_minutes_do_not_count() {
        let t = Throttle::default();
        let keys = [Key::Name("eva")];
        t.fail(&keys, 0);
        t.fail(&keys, 60);
        assert!(!t.fail(&keys, 200));
    }

    #[test]
    fn success_clears_the_name_but_not_the_address() {
        let t = Throttle::default();
        let keys = [Key::Name("eva"), Key::Address("192.0.2.1")];
        t.fail(&keys, 0);
        t.fail(&keys, 1);
        t.succeed("eva");
        assert!(!t.fail(&[Key::Name("eva")], 2));
        assert!(t.fail(&[Key::Address("192.0.2.1")], 2));
    }
}
