//! What is half done ([`losos_sign_in_core::factor::pending`]), behind a
//! lock and with ring's random bytes. A restart forgets it, and the person
//! starts that step over.

use super::totp::Totp;
use crate::ring_crypto::RingCrypto;
use losos_sign_in_core::factor::pending::Pending as Entries;
pub use losos_sign_in_core::factor::pending::{Purpose, Window};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The entries, shared by every request.
#[derive(Default)]
pub struct Pending {
    entries: Mutex<Entries>,
}

impl Pending {
    fn lock(&self) -> MutexGuard<'_, Entries> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A new challenge for `purpose`.
    ///
    /// # Errors
    /// When the operating system gives no random bytes.
    pub fn challenge(&self, purpose: Purpose, now: u64) -> anyhow::Result<Vec<u8>> {
        self.lock().challenge(&RingCrypto, purpose, now)
    }

    /// What `challenge` was for, once: it is gone after, and when late.
    #[must_use]
    pub fn take(&self, challenge: &[u8], now: u64) -> Option<Purpose> {
        self.lock().take(challenge, now)
    }

    /// Hold `app` for `name` until its first code confirms it.
    pub fn hold_app(&self, name: &str, app: Totp, now: u64) {
        self.lock().hold_app(name, app, now);
    }

    /// The app held for `name`, if it is still in time.
    #[must_use]
    pub fn held_app(&self, name: &str, now: u64) -> Option<Totp> {
        self.lock().held_app(name, now)
    }

    /// Forget the app held for `name`.
    pub fn drop_app(&self, name: &str) {
        self.lock().drop_app(name);
    }

    /// The session with `digest` typed its password again at `now`.
    pub fn elevate(&self, digest: &str, now: u64) {
        self.lock().elevate(digest, now);
    }

    /// Until when the session with `digest` may change factors, if it may.
    #[must_use]
    pub fn elevated_until(&self, digest: &str, now: u64) -> Option<u64> {
        self.lock().elevated_until(digest, now)
    }
}
