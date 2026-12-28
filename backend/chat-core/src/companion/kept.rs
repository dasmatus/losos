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
mod tests;
