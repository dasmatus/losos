//! Signing in, checking a request, signing out: the HTTP layer's three
//! questions, answered from the people file, the session store and the
//! throttle.

use super::audit::Event;
use super::factor::pending::Pending;
use super::factor::seal::SealKey;
use super::rules::{Decision, Level};
use super::store::{Session, Store};
use super::throttle::Throttle;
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
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get(person, email, session), copy(decision))]
pub struct Verdict {
    decision: Decision,
    person: Option<Person>,
    email: String,
    session: Option<Session>,
}

/// The sign-in service.
#[derive(losos_fields::Fields)]
#[fields(get(people, store, throttle, seal, pending), edit(store, pending))]
pub struct Service {
    people: People,
    store: Store,
    throttle: Throttle,
    /// Seals authenticator app secrets; none, and no app can be added.
    seal: Option<SealKey>,
    pending: Pending,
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
            Token::fresh(&crate::ring_crypto::RingCrypto)
                .and_then(|random| hash_password(&crate::setup::Secret::new(random.expose())))
                .unwrap_or_default()
        });
        let _ = verify_password(decoy, password);
        false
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
        let Some((session, person)) = self.live(token, now) else {
            return nobody;
        };
        let mut decision = Decision::of(person.groups(), session.level(), path);
        // Not knowing whether they have a second step counts as having one.
        if session.level() < Level::TwoFactor && self.has_factor(person.name()).unwrap_or(true) {
            decision = Decision::SignIn;
        }
        let email = self.email_of(person.name());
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
            .find(|p| *p.name() == name)
            .map_or_default(|p| p.email().clone())
    }

    /// End the session behind `token`, if there is one.
    pub fn sign_out(&self, token: &Token, address: &str, now: u64) {
        if let Ok(Some(session)) = self.store.find(token, now) {
            Event::SignedOut.record(session.name(), address);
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
        if let Err(e) = self.store.forget_browsers(now) {
            tracing::error!(error = %e, "sweeping known browsers");
        }
    }
}
