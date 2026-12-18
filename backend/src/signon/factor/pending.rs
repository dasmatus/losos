//! What is half done, kept in memory for minutes: the challenge of each
//! passkey ceremony, an authenticator app shown but not yet confirmed by
//! its first code, and the sessions whose password was typed again. A
//! restart forgets them, and the person starts that step over.

use super::totp::Totp;
use ring::rand::SecureRandom;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// How long each kind of entry lasts, and how many are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// Seconds a passkey challenge may be answered in.
    Ceremony,
    /// Seconds a password typed again opens changes to factors for.
    Elevation,
    /// Seconds an app shown may be confirmed in.
    AppSetup,
    /// Entries of each kind kept before the oldest go.
    Entries,
}

impl Window {
    /// The number.
    #[must_use]
    pub fn value(self) -> u64 {
        match self {
            Self::Ceremony | Self::Elevation => 300,
            Self::AppSetup => 600,
            Self::Entries => 1_024,
        }
    }
}

/// What a passkey challenge was handed out for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Purpose {
    /// Adding a passkey, in the session with this digest, for this person.
    Register { digest: String, name: String },
    /// The second step of the session with this digest.
    Second { digest: String, name: String },
    /// Signing in with a passkey alone.
    SignIn,
}

/// The entries, each map behind its own lock.
#[derive(Default)]
pub struct Pending {
    ceremonies: Mutex<HashMap<Vec<u8>, (Purpose, u64)>>,
    apps: Mutex<HashMap<String, (Totp, u64)>>,
    elevations: Mutex<HashMap<String, u64>>,
}

impl Pending {
    fn lock<T>(map: &Mutex<T>) -> MutexGuard<'_, T> {
        map.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Room for one more in `map`: past ones go, then the oldest.
    fn room<K: Clone + Eq + std::hash::Hash, V>(
        map: &mut HashMap<K, V>,
        at: impl Fn(&V) -> u64,
        window: Window,
        now: u64,
    ) {
        map.retain(|_, value| now.saturating_sub(at(value)) < window.value());
        let full = u64::try_from(map.len()).unwrap_or(u64::MAX) >= Window::Entries.value();
        if full {
            let oldest = map
                .iter()
                .min_by_key(|(_, v)| at(v))
                .map(|(k, _)| k.clone());
            if let Some(key) = oldest {
                map.remove(&key);
            }
        }
    }

    /// A new challenge for `purpose`.
    ///
    /// # Errors
    /// When the operating system gives no random bytes.
    pub fn challenge(&self, purpose: Purpose, now: u64) -> anyhow::Result<Vec<u8>> {
        let mut challenge = vec![0_u8; 32];
        ring::rand::SystemRandom::new()
            .fill(&mut challenge)
            .map_err(|_| anyhow::anyhow!("no random bytes for a challenge"))?;
        let mut map = Self::lock(&self.ceremonies);
        Self::room(&mut map, |(_, at)| *at, Window::Ceremony, now);
        map.insert(challenge.clone(), (purpose, now));
        Ok(challenge)
    }

    /// What `challenge` was for, once: it is gone after, and when late.
    #[must_use]
    pub fn take(&self, challenge: &[u8], now: u64) -> Option<Purpose> {
        let (purpose, at) = Self::lock(&self.ceremonies).remove(challenge)?;
        (now.saturating_sub(at) < Window::Ceremony.value()).then_some(purpose)
    }

    /// Hold `app` for `name` until its first code confirms it.
    pub fn hold_app(&self, name: &str, app: Totp, now: u64) {
        let mut map = Self::lock(&self.apps);
        Self::room(&mut map, |(_, at)| *at, Window::AppSetup, now);
        map.insert(name.to_owned(), (app, now));
    }

    /// The app held for `name`, if it is still in time.
    #[must_use]
    pub fn held_app(&self, name: &str, now: u64) -> Option<Totp> {
        let map = Self::lock(&self.apps);
        let (app, at) = map.get(name)?;
        (now.saturating_sub(*at) < Window::AppSetup.value()).then(|| app.clone())
    }

    /// Forget the app held for `name`.
    pub fn drop_app(&self, name: &str) {
        Self::lock(&self.apps).remove(name);
    }

    /// The session with `digest` typed its password again at `now`.
    pub fn elevate(&self, digest: &str, now: u64) {
        let mut map = Self::lock(&self.elevations);
        Self::room(&mut map, |at| *at, Window::Elevation, now);
        map.insert(digest.to_owned(), now);
    }

    /// Until when the session with `digest` may change factors, if it may.
    #[must_use]
    pub fn elevated_until(&self, digest: &str, now: u64) -> Option<u64> {
        let at = *Self::lock(&self.elevations).get(digest)?;
        let until = at.saturating_add(Window::Elevation.value());
        (now < until).then_some(until)
    }
}
