//! The nonces already answered. The caller holds the lock around it.

use alloc::{collections::BTreeMap, string::String};

use super::{Refusal, Span};

/// How much the window holds at most.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Bound {
    /// Only holders of a seeded key get as far as the replay check, so this
    /// is a bound, not a defence.
    Nonces = 100_000,
}

/// Nonces seen in the last [`Span::Replay`], each with when.
#[derive(Debug, Default)]
pub struct NonceWindow {
    seen: BTreeMap<String, i64>,
}

impl NonceWindow {
    /// Record `nonce`, whose case does not make it another one; refuse it
    /// if it was already seen.
    ///
    /// # Errors
    /// [`Refusal::Replayed`], for a full window too.
    pub fn admit(&mut self, nonce: &str, now: i64) -> Result<(), Refusal> {
        let nonce = nonce.to_ascii_lowercase();
        self.seen.retain(|_, at| now - *at < Span::Replay.secs());
        if self.seen.contains_key(&nonce) {
            return Err(Refusal::Replayed);
        }
        if self.seen.len() >= Bound::Nonces as usize {
            // Full of live nonces: refusing is safe, forgetting is not.
            return Err(Refusal::Replayed);
        }
        self.seen.insert(nonce, now);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
