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
mod tests {
    use alloc::format;

    use super::*;

    #[test]
    fn a_nonce_is_admitted_once_until_it_is_forgotten() {
        let mut window = NonceWindow::default();
        assert_eq!(window.admit("a", 1000), Ok(()));
        assert_eq!(window.admit("A", 1599), Err(Refusal::Replayed));
        assert_eq!(window.admit("b", 1599), Ok(()));
        assert_eq!(window.admit("a", 1000 + Span::Replay.secs()), Ok(()));
    }

    #[test]
    fn a_window_full_of_live_nonces_refuses_rather_than_forgets() {
        let mut window = NonceWindow::default();
        for index in 0..100_000 {
            // The window is swept on every call, so fill it without calling.
            window.seen.insert(format!("{index}"), 1000);
        }
        assert_eq!(window.admit("new", 1000), Err(Refusal::Replayed));
        assert_eq!(window.admit("new", 1600), Ok(()));
    }
}
