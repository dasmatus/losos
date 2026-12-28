//! Who may change factors: someone signed in, past the second step when
//! they have one, who typed their password again a moment ago.

use super::super::audit::Event;
use super::super::rules::Level;
use super::super::service::Service;
use super::super::throttle::Key;
use super::super::token::Token;
use crate::people::{Person, TWO_FACTOR};

/// Why a change to factors was not made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// No session: sign in.
    SignIn,
    /// The session has not passed the second step yet.
    SecondStep,
    /// The password was not typed again lately.
    Elevate,
    /// A wrong password or code, or a passkey that did not check out.
    Refused,
    /// Too many wrong passwords; wait.
    Banned,
    /// The box cannot keep this kind of factor, or the store failed.
    Unavailable,
}

impl Gate {
    /// The name the account pane reads.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::SignIn => "signIn",
            Self::SecondStep => "secondFactor",
            Self::Elevate => "elevation",
            Self::Refused => "refused",
            Self::Banned => "banned",
            Self::Unavailable => "unavailable",
        }
    }
}

impl Service {
    /// The person behind `token`, past any second step.
    ///
    /// # Errors
    /// [`Gate::SignIn`] or [`Gate::SecondStep`], or [`Gate::Unavailable`]
    /// when the store cannot say whether there is a second step.
    pub fn signed(&self, token: Option<&Token>, now: u64) -> Result<(Token, Person), Gate> {
        let token = token.ok_or(Gate::SignIn)?;
        let (session, person) = self.live(token, now).ok_or(Gate::SignIn)?;
        let marked = person.groups().iter().any(|g| g == TWO_FACTOR);
        if session.level() < Level::TwoFactor {
            let holds = self
                .has_factor(person.name())
                .map_err(|_| Gate::Unavailable)?;
            if marked || holds {
                return Err(Gate::SecondStep);
            }
        }
        Ok((token.clone(), person))
    }

    /// As [`Service::signed`], and the password typed again lately.
    ///
    /// # Errors
    /// [`Gate::Elevate`] past the window, or as [`Service::signed`].
    pub fn owner(&self, token: Option<&Token>, now: u64) -> Result<(Token, Person), Gate> {
        let (token, person) = self.signed(token, now)?;
        self.pending()
            .elevated_until(&token.digest(), now)
            .ok_or(Gate::Elevate)?;
        Ok((token, person))
    }

    /// Check the password of the person behind `token` again, and open
    /// changes to their factors for five minutes; when they end.
    ///
    /// # Errors
    /// [`Gate::Refused`] for a wrong password, [`Gate::Banned`] after many.
    pub fn elevate(
        &self,
        token: Option<&Token>,
        password: &str,
        address: &str,
        now: u64,
    ) -> Result<u64, Gate> {
        let (token, person) = self.signed(token, now)?;
        let inside = Key::Inside(person.name());
        if self.throttle().banned(&[inside], now) {
            Event::WhileBanned.record(person.name(), address);
            return Err(Gate::Banned);
        }
        let hash = self
            .people()
            .with_hash(person.name())
            .ok()
            .flatten()
            .map(|(_, h)| h);
        let right = crate::signin::validate_candidate(password)
            .is_ok_and(|secret| self.password_matches(hash.as_deref(), &secret));
        if !right {
            let event = if self.throttle().fail(&[inside, Key::Address(address)], now) {
                Event::Banned
            } else {
                Event::Refused
            };
            event.record(person.name(), address);
            return Err(Gate::Refused);
        }
        self.throttle().succeed(inside);
        self.pending().elevate(&token.digest(), now);
        self.pending()
            .elevated_until(&token.digest(), now)
            .ok_or(Gate::Unavailable)
    }

    /// Note that `name` changed a factor, and raise the session that did
    /// it: adding a factor proves it, and the new mark would otherwise
    /// send them to a second step at once.
    pub(super) fn changed(&self, token: &Token, name: &str, address: &str, event: Event) {
        if event == Event::FactorAdded {
            if let Err(e) = self.store().raise(token, Level::TwoFactor) {
                tracing::error!(error = %e, "raising a session");
            }
        }
        event.record(name, address);
    }
}
