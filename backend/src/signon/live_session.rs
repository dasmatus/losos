//! Whose session a token opens now: the session must be within its limits,
//! and its person known, enabled, and not signed out of everything since.

use super::service::Service;
use super::store::Session;
use super::token::Token;
use crate::people::Person;

impl Service {
    /// The session behind `token` at `now` and its person. A session begun
    /// before the account was disabled or removed ends here, also when the
    /// account was enabled or made again since.
    pub(super) fn live(&self, token: &Token, now: u64) -> Option<(Session, Person)> {
        let session = self
            .store()
            .find(token, now)
            .inspect_err(|e| tracing::error!(error = %e, "reading a session"))
            .ok()
            .flatten()?;
        let person = self
            .people()
            .holding(session.name(), session.created())
            .inspect_err(|e| tracing::error!(error = %e, "reading the people file"))
            .ok()?;
        if person.is_none() {
            if let Err(e) = self.store().end(token) {
                tracing::error!(error = %e, "ending a session");
            }
        }
        Some((session, person?))
    }
}
