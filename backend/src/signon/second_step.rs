//! The second step after a password: a code from the authenticator app or
//! a passkey kept on the box. Either raises the session to two factors.

use super::audit::Event;
use super::factor::pending::Purpose;
use super::factor::rows::AppRow;
use super::factor::totp::Totp;
use super::passkey::assert::Asserted;
use super::passkey::options::Options;
use super::passkey::party::Party;
use super::passkey::wire::{AssertionReply, Credential};
use super::rules::Level;
use super::service::{Refusal, Service};
use super::throttle::Key;
use super::token::Token;
use crate::people::TWO_FACTOR;
use crate::ring_crypto::RingCrypto;
use serde_json::Value;

/// Whose session waits at the second step, and what they can answer with.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Waiting {
    name: String,
    app: bool,
    passkeys: bool,
}

impl Service {
    /// Whether `name` has an app or a passkey kept here.
    ///
    /// # Errors
    /// When the store fails: whoever asks must then not let anyone pass who
    /// would have been asked for a second step.
    pub fn has_factor(&self, name: &str) -> anyhow::Result<bool> {
        self.store()
            .rows(|rows| rows.any(name))
            .inspect_err(|e| tracing::error!(error = %e, "reading second factors"))
    }

    /// The person behind `token` when their session still needs a second
    /// step: marked for one, or holding a factor, at one factor.
    #[must_use]
    pub fn waiting(&self, token: &Token, now: u64) -> Option<Waiting> {
        let (session, person) = self.live(token, now)?;
        let marked = person.groups().iter().any(|g| g == TWO_FACTOR);
        let summary = self.store().rows(|rows| rows.summary(person.name())).ok()?;
        let holds = summary.app() || !summary.passkeys().is_empty();
        (session.level() < Level::TwoFactor && (marked || holds)).then_some(Waiting {
            name: person.into_name(),
            app: summary.app(),
            passkeys: !summary.passkeys().is_empty(),
        })
    }

    /// Note a wrong answer for `name` from `address`.
    fn wrong(&self, name: &str, address: &str, now: u64) -> Refusal {
        let banned = self
            .throttle()
            .fail(&[Key::Inside(name), Key::Address(address)], now);
        let event = if banned {
            Event::Banned
        } else {
            Event::SecondRefused
        };
        event.record(name, address);
        Refusal::Wrong
    }

    fn passed(&self, token: &Token, name: &str, address: &str) -> Result<(), Refusal> {
        self.throttle().succeed(Key::Inside(name));
        self.store().raise(token, Level::TwoFactor).map_err(|e| {
            tracing::error!(error = %e, "raising a session");
            Refusal::Wrong
        })?;
        Event::SecondStep.record(name, address);
        Ok(())
    }

    /// Take `code` from the app of the person behind `token`.
    ///
    /// # Errors
    /// [`Refusal`] for a wrong or used code, a ban, or no app.
    pub fn second_by_app(
        &self,
        token: &Token,
        code: &str,
        address: &str,
        now: u64,
    ) -> Result<(), Refusal> {
        let waiting = self.waiting(token, now).ok_or(Refusal::Wrong)?;
        let name = waiting.name;
        if self.throttle().banned(&[Key::Inside(&name)], now) {
            Event::WhileBanned.record(&name, address);
            return Err(Refusal::Banned);
        }
        let row = self.store().rows(|rows| rows.app(&name)).ok().flatten();
        let secret = row
            .as_ref()
            .zip(self.seal().as_ref())
            .and_then(|(row, seal)| seal.open(&name, row.sealed()));
        let step = secret.and_then(|secret| {
            Totp::from_bytes(secret).check(code, now, row.as_ref().and_then(AppRow::used_step))
        });
        let accepted = step.is_some_and(|step| {
            self.store()
                .rows(|rows| rows.use_step(&name, step))
                .unwrap_or(false)
        });
        if !accepted {
            return Err(self.wrong(&name, address, now));
        }
        self.passed(token, &name, address)
    }

    /// Options for the passkeys of the person behind `token`, opened at
    /// `host`.
    #[must_use]
    pub fn second_options(&self, token: &Token, host: &str, now: u64) -> Option<Value> {
        let party = Party::of(host)?;
        let waiting = self.waiting(token, now)?;
        let ids: Vec<Vec<u8>> = self
            .store()
            .rows(|rows| rows.passkeys(&waiting.name))
            .ok()?
            .into_iter()
            .map(|key| key.id().clone())
            .filter(|id| {
                self.store()
                    .rows(|rows| rows.serves(id, party.id()))
                    .unwrap_or(false)
            })
            .collect();
        let purpose = Purpose::Second {
            digest: token.digest(),
            name: waiting.name,
        };
        let challenge = self.pending().challenge(purpose, now).ok()?;
        Some(Options::get(&party, &challenge, &ids))
    }

    /// Take a passkey's answer as the second step of `token`'s session.
    ///
    /// # Errors
    /// [`Refusal::Wrong`] for anything that does not check out.
    pub fn second_by_passkey(
        &self,
        token: &Token,
        host: &str,
        reply: &Credential<AssertionReply>,
        address: &str,
        now: u64,
    ) -> Result<(), Refusal> {
        let party = Party::of(host).ok_or(Refusal::Wrong)?;
        let waiting = self.waiting(token, now).ok_or(Refusal::Wrong)?;
        let name = waiting.name;
        let asserted =
            Asserted::read(&party, reply).ok_or_else(|| self.wrong(&name, address, now))?;
        let expected = Purpose::Second {
            digest: token.digest(),
            name: name.clone(),
        };
        if self.pending().take(asserted.challenge(), now) != Some(expected) {
            return Err(self.wrong(&name, address, now));
        }
        let stored = self
            .store()
            .rows(|rows| rows.passkey(asserted.id()))
            .ok()
            .flatten();
        let stored = stored.filter(|key| {
            *key.name() == name
                && self
                    .store()
                    .rows(|rows| rows.serves(key.id(), party.id()))
                    .unwrap_or(false)
        });
        let count = stored.as_ref().and_then(|key| {
            asserted.verify(&RingCrypto, &party, key.cose(), key.sign_count(), false)
        });
        let Some((key, count)) = stored.zip(count) else {
            return Err(self.wrong(&name, address, now));
        };
        if let Err(e) = self
            .store()
            .rows(|rows| rows.touch_passkey(key.id(), count, now))
        {
            tracing::error!(error = %e, "counting a passkey's use");
        }
        self.passed(token, &name, address)
    }
}
