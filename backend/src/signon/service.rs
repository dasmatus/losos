//! Signing in, checking a request, signing out: the HTTP layer's three
//! questions, answered from the people file, the session file and the
//! throttle.

use super::audit::Event;
use super::factor::pending::Pending;
use super::factor::seal::SealKey;
use super::rules::{Decision, Level};
use super::store::{Session, Store};
use super::throttle::{Key, Throttle};
use super::token::Token;
use crate::people::{hash_password, verify_password, People, Person};
use std::sync::{Mutex, OnceLock};

/// Why a sign-in did not begin a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Wrong name or password, or a disabled account: the same answer.
    Wrong,
    /// Too many wrong tries; the password was not checked.
    Banned,
}

/// What nginx is told about one request.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub decision: Decision,
    pub person: Option<Person>,
    pub email: String,
    pub session: Option<Session>,
}

/// The sign-in service.
pub struct Service {
    pub(super) people: People,
    pub(super) store: Store,
    pub(super) throttle: Throttle,
    /// Seals authenticator app secrets; none, and no app can be added.
    pub(super) seal: Option<SealKey>,
    pub(super) pending: Pending,
    /// One password hash at a time: each costs 64 MiB.
    hashing: Mutex<()>,
    /// Checked when the name is unknown, so both cost the same time.
    decoy: OnceLock<String>,
}

impl Service {
    /// A service over `people` with sessions in `store`.
    #[must_use]
    pub fn new(people: People, store: Store) -> Service {
        Service {
            people,
            store,
            throttle: Throttle::default(),
            seal: None,
            pending: Pending::default(),
            hashing: Mutex::new(()),
            decoy: OnceLock::new(),
        }
    }

    /// The same service, sealing app secrets with `key`.
    #[must_use]
    pub fn with_seal(self, key: SealKey) -> Service {
        Service {
            seal: Some(key),
            ..self
        }
    }

    pub(super) fn password_matches(
        &self,
        hash: Option<&str>,
        password: &crate::setup::Secret,
    ) -> bool {
        let _one = self
            .hashing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(hash) = hash {
            return verify_password(hash, password);
        }
        let decoy = self.decoy.get_or_init(|| {
            Token::fresh()
                .and_then(|random| hash_password(&crate::setup::Secret::new(random.expose())))
                .unwrap_or_default()
        });
        let _ = verify_password(decoy, password);
        false
    }

    /// Check `name` and `password` from `address`, and begin a session.
    ///
    /// # Errors
    /// [`Refusal`] for a wrong password or a ban; a failure to read the
    /// people file or write the session counts as [`Refusal::Wrong`] after
    /// it is logged.
    pub fn sign_in(
        &self,
        name: &str,
        password: &str,
        address: &str,
        remember: bool,
        now: u64,
    ) -> Result<Token, Refusal> {
        let keys = [Key::Name(name), Key::Address(address)];
        if self.throttle.banned(&keys, now) {
            Event::WhileBanned.record(name, address);
            return Err(Refusal::Banned);
        }
        let found = self.people.with_hash(name).unwrap_or_else(|e| {
            tracing::error!(error = %e, "reading the people file");
            None
        });
        let right = crate::signin::validate_candidate(password).is_ok_and(|secret| {
            self.password_matches(found.as_ref().map(|(_, h)| h.as_str()), &secret)
        });
        if !right || found.is_none() {
            let event = if self.throttle.fail(&keys, now) {
                Event::Banned
            } else {
                Event::Refused
            };
            event.record(name, address);
            return Err(Refusal::Wrong);
        }
        self.throttle.succeed(name);
        let token = self
            .store
            .begin(name, Level::OneFactor, remember, now)
            .map_err(|e| {
                tracing::error!(error = %e, "writing a session");
                Refusal::Wrong
            })?;
        Event::SignedIn.record(name, address);
        Ok(token)
    }

    /// Who `token` belongs to and whether they may open `path` at `now`.
    #[must_use]
    pub fn check(&self, token: Option<&Token>, path: &str, now: u64) -> Verdict {
        let nobody = Verdict {
            decision: Decision::SignIn,
            person: None,
            email: String::new(),
            session: None,
        };
        let Some(token) = token else { return nobody };
        let session = self.store.find(token, now).unwrap_or_else(|e| {
            tracing::error!(error = %e, "reading a session");
            None
        });
        let Some(session) = session else {
            return nobody;
        };
        let person = self.people.get(&session.name).ok().flatten();
        let Some(person) = person else {
            // Removed or disabled since: their sessions end now.
            let _ = self.store.end_person(&session.name);
            return nobody;
        };
        let mut decision = Decision::of(&person.groups, session.level, path);
        if session.level < Level::TwoFactor && self.has_factor(&person.name) {
            decision = Decision::SignIn;
        }
        let email = self.email_of(&person.name);
        Verdict {
            decision,
            person: Some(person),
            email,
            session: Some(session),
        }
    }

    fn email_of(&self, name: &str) -> String {
        let listed = self.people.list().unwrap_or_default();
        listed
            .into_iter()
            .find(|p| p.name == name)
            .map(|p| p.email)
            .unwrap_or_default()
    }

    /// End the session behind `token`, if there is one.
    pub fn sign_out(&self, token: &Token, address: &str, now: u64) {
        if let Ok(Some(session)) = self.store.find(token, now) {
            Event::SignedOut.record(&session.name, address);
        }
        if let Err(e) = self.store.end(token) {
            tracing::error!(error = %e, "ending a session");
        }
    }

    /// Delete expired sessions; the binary calls this on a timer.
    pub fn sweep(&self, now: u64) {
        if let Err(e) = self.store.sweep(now) {
            tracing::error!(error = %e, "sweeping sessions");
        }
    }
}
