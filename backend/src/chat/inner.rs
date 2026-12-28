//! What every part of chat reads through: the service's token, the clock and
//! whose a token is.

use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{ChatError, Inner, Owner, Service};

impl Inner {
    pub(super) fn server_name(&self) -> &str {
        self.config.settings().server_name()
    }

    /// lososd at the homeserver, with the token it has now.
    pub(super) fn service(&self) -> Result<Service<'_>, ChatError> {
        match std::fs::read_to_string(self.config.as_token_file()) {
            Ok(token) if !token.trim().is_empty() => Ok(Service::new(
                &*self.homeserver,
                self.server_name(),
                token.trim().to_string(),
            )),
            _ => Err(ChatError::NotUp),
        }
    }

    pub(super) fn now(&self) -> Duration {
        self.started.elapsed()
    }

    /// A transaction ID no other event has: `<by>-<nanoseconds>-<count>`.
    pub(super) fn transaction(&self, by: &str) -> String {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let nanos = since.map_or(0, |time| time.as_nanos());
        format!("{by}-{nanos}-{}", self.sent.fetch_add(1, Ordering::Relaxed))
    }

    pub(super) fn remember(&self, token: &str, owner: Owner) {
        let key = crate::box_id::BoxId::sha256(token.as_bytes());
        Self::lock(&self.owners).remember(key, owner, self.now());
    }

    /// Whose token this is, asking the homeserver when it is not known yet.
    /// `None`: the homeserver does not know the token.
    pub(super) fn owner_of(&self, token: &str) -> Result<Option<Owner>, ChatError> {
        let key = crate::box_id::BoxId::sha256(token.as_bytes());
        if let Some(owner) = Self::lock(&self.owners).recall(&key, self.now()) {
            return Ok(Some(owner));
        }
        let owner = Owner::ask(&*self.homeserver, token)?;
        if let Some(owner) = &owner {
            self.remember(token, owner.clone());
        }
        Ok(owner)
    }

    pub(super) fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
        shared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
