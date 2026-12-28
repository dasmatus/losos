//! The claim's reply, kept in memory so it can be given a second time. The
//! claim hands back the admin key once, and a proxy that gave up waiting
//! would leave the owner locked out of a box with no shell. So the same
//! password gets the same reply again within [`Grace`], and nothing else
//! does. The digest lives only in the process, never on disk.

use alloc::string::{String, ToString as _};
use core::time::Duration;

use sha2::{Digest as _, Sha256};

/// How long after a claim the same password can ask for the reply again:
/// long enough for a browser to retry a request that timed out.
pub struct Grace;

impl Grace {
    /// The window, its last moment included.
    #[must_use]
    pub fn window() -> Duration {
        Duration::from_mins(15)
    }
}

/// The claim lososd last answered.
#[derive(Debug, Clone)]
struct Receipt {
    salt: [u8; 16],
    digest: [u8; 32],
    user: String,
    at: Duration,
}

/// The daemon's memory of its last successful claim. One, not a list: a box
/// is claimed once. Every time here is how long the daemon has been up.
#[derive(Debug, Default)]
pub struct Receipts {
    last: Option<Receipt>,
}

impl Receipts {
    /// Note that `password` was just set for `user`, at `now`, with random
    /// bytes as `salt`.
    pub fn remember(&mut self, user: &str, password: &str, salt: [u8; 16], now: Duration) {
        self.last = Some(Receipt {
            salt,
            digest: Self::digest(&salt, password),
            user: user.to_string(),
            at: now,
        });
    }

    /// Drop the claim, for a box with no salt to remember it by: a digest
    /// salted with something guessable is worse than no replay.
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// The account the claim set, when `password` is the one it set and the
    /// window is still open at `now`; `None` otherwise.
    #[must_use]
    pub fn replay(&self, password: &str, now: Duration) -> Option<&str> {
        let receipt = self.last.as_ref()?;
        if now.saturating_sub(receipt.at) > Grace::window() {
            return None;
        }
        if !Self::same(&Self::digest(&receipt.salt, password), &receipt.digest) {
            return None;
        }
        Some(&receipt.user)
    }

    pub(crate) fn digest(salt: &[u8; 16], password: &str) -> [u8; 32] {
        Sha256::new()
            .chain_update(salt)
            .chain_update(password.as_bytes())
            .finalize()
            .into()
    }

    /// Equal without an early exit, so the comparison's timing says nothing
    /// about how many leading bytes matched.
    fn same(left: &[u8; 32], right: &[u8; 32]) -> bool {
        left.iter()
            .zip(right)
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
    }
}
