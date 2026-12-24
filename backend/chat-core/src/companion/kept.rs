//! The answers of LosOS Login's kept for a minute, so a busy AI tool does
//! not cost it a password hash per call. Times are read off one clock that
//! only goes forward, as the time since its start.

use alloc::collections::BTreeMap;
use core::time::Duration;

use super::Grant;

/// The limits on kept answers.
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
pub enum KeptLimit {
    /// The seconds an answer is kept at most.
    Seconds = 60,
    /// The most answers kept at once.
    Answers = 256,
}

impl KeptLimit {
    #[must_use]
    pub fn value(self) -> u16 {
        self as u16
    }
}

/// The answers kept, by the hash of the token and its address, each with
/// the time it runs out.
#[derive(Debug, Default)]
pub struct KeptGrants(BTreeMap<[u8; 32], (Grant, Duration)>);

impl KeptGrants {
    /// The kept answer under `key`; one that has run out is dropped.
    pub fn recall(&mut self, key: &[u8; 32], now: Duration) -> Option<Grant> {
        match self.0.get(key) {
            Some((grant, until)) if *until > now => return Some(grant.clone()),
            Some(_) => {
                self.0.remove(key);
            }
            None => {}
        }
        None
    }

    /// Keep an answer for a minute, or the `left` seconds its token has.
    pub fn keep(&mut self, key: [u8; 32], grant: Grant, left: u64, now: Duration) {
        let most = Duration::from_secs(u64::from(KeptLimit::Seconds.value()));
        let until = now + most.min(Duration::from_secs(left));
        self.make_room(now);
        self.0.insert(key, (grant, until));
    }

    /// When the table is full: first drop what has run out, else give up
    /// the grant that would run out soonest. Never the whole table at once:
    /// one flood of sign-ins must not empty it for everyone already on the
    /// box.
    fn make_room(&mut self, now: Duration) {
        let most = usize::from(KeptLimit::Answers.value());
        if self.0.len() < most {
            return;
        }
        self.0.retain(|_, (_, until)| *until > now);
        if self.0.len() < most {
            return;
        }
        let soonest = self.0.iter().min_by_key(|(_, (_, until))| *until);
        if let Some(key) = soonest.map(|(key, _)| *key) {
            self.0.remove(&key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Client, Grant};
    use super::{Duration, KeptGrants, KeptLimit};

    fn grant(person: &str) -> Grant {
        Grant {
            person: person.into(),
            client: Client::Companion,
        }
    }

    #[test]
    fn a_full_table_loses_the_stale_then_the_soonest_not_everything() {
        let now = Duration::from_secs(1_000);
        let keep = Duration::from_secs(u64::from(KeptLimit::Seconds.value()));
        let most = usize::from(KeptLimit::Answers.value());
        // Full, with one expired entry: the expired one goes and every live
        // one stays.
        let mut kept = KeptGrants::default();
        for slot in 0..u8::MAX {
            kept.0.insert(
                [slot; 32],
                (
                    grant("matus"),
                    now + keep + Duration::from_secs(slot.into()),
                ),
            );
        }
        kept.0.insert(
            [0xff; 32],
            (
                grant("stale"),
                now.checked_sub(Duration::from_secs(1)).unwrap(),
            ),
        );
        assert_eq!(kept.0.len(), most);
        kept.make_room(now);
        assert_eq!(kept.0.len(), most - 1);
        assert!(!kept.0.contains_key(&[0xff; 32]));
        assert!(kept.0.contains_key(&[0; 32]) && kept.0.contains_key(&[254; 32]));
        // Nothing expired: the grant that would run out soonest goes, one
        // slot at a time, and the rest of the table is untouched.
        kept.0.insert(
            [0xff; 32],
            (grant("late"), now + keep + Duration::from_secs(1000)),
        );
        assert_eq!(kept.0.len(), most);
        kept.make_room(now);
        assert_eq!(kept.0.len(), most - 1);
        assert!(!kept.0.contains_key(&[0; 32]), "the soonest was given up");
        assert!(kept.0.contains_key(&[1; 32]) && kept.0.contains_key(&[0xff; 32]));
    }

    #[test]
    fn an_answer_lasts_a_minute_and_never_past_its_token() {
        let mut kept = KeptGrants::default();
        let start = Duration::from_secs(5);
        kept.keep([1; 32], grant("eva"), 3_600, start);
        kept.keep([2; 32], grant("eva"), 10, start);
        assert!(kept.recall(&[1; 32], Duration::from_secs(64)).is_some());
        assert!(kept.recall(&[1; 32], Duration::from_secs(65)).is_none());
        assert!(kept.recall(&[2; 32], Duration::from_secs(14)).is_some());
        assert!(kept.recall(&[2; 32], Duration::from_secs(15)).is_none());
    }
}
