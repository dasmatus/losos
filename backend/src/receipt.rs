//! The claim's reply, kept so it can be given a second time
//! ([`losos_owner_core::receipt`]), on this process's clock and with a salt
//! from the kernel. Used by [`crate::losos::cmd_claim`].

use std::time::Instant;

use losos_owner_core::receipt;

/// The daemon's memory of its last successful claim.
#[derive(Debug)]
pub struct Receipts {
    started: Instant,
    kept: receipt::Receipts,
}

impl Default for Receipts {
    fn default() -> Self {
        Receipts {
            started: Instant::now(),
            kept: receipt::Receipts::default(),
        }
    }
}

impl Receipts {
    /// Note that `password` was just set for `user`, as of now. Without a
    /// salt from the kernel nothing is remembered: the claim itself has
    /// already succeeded, and losing the replay is the safer failure.
    pub fn remember(&mut self, user: &str, password: &str) {
        if let Ok(salt) = crate::io_backend::random_bytes() {
            let now = self.started.elapsed();
            self.kept.remember(user, password, salt, now);
        } else {
            tracing::warn!("no random salt; this claim cannot be replayed");
            self.kept.forget();
        }
    }

    /// The account the claim set, when `password` is the one it set and the
    /// window is still open; `None` otherwise.
    #[must_use]
    pub fn replay(&self, password: &str) -> Option<&str> {
        self.kept.replay(password, self.started.elapsed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remember_salts_from_the_kernel_and_replays() {
        // Drawn at run time: the test is about equality, not about a value.
        let bytes = crate::io_backend::random_bytes::<32>().expect("the system's randomness");
        let pw = String::from_utf8_lossy(&bytes).into_owned();
        let mut receipts = Receipts::default();
        receipts.remember("notshared", &pw);
        assert_eq!(receipts.replay(&pw), Some("notshared"));
    }
}
