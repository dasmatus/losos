//! A signed-in admin's session.

use alloc::string::String;

use losos_sign_in_core::lifetime::Lifetime;

#[derive(Debug)]
pub(crate) struct Session {
    name: String,
    began: u64,
    seen: u64,
}

impl Session {
    pub(crate) fn begin(name: String, now: u64) -> Self {
        Self {
            name,
            began: now,
            seen: now,
        }
    }

    /// Two hours without use end it, and twelve in any case.
    pub(crate) fn live(&self, now: u64) -> bool {
        now.saturating_sub(self.seen) < Lifetime::idle(false)
            && now.saturating_sub(self.began) < Lifetime::absolute(false)
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn seen(&self) -> u64 {
        self.seen
    }

    /// Whose it is, used at `now`.
    pub(crate) fn used(&mut self, now: u64) -> &str {
        self.seen = now;
        &self.name
    }
}
