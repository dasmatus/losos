//! Signing in with a passkey alone: the device names the person by the
//! handle kept with their passkeys, and must have checked them itself (a
//! PIN, a fingerprint), so the session counts as two factors.

use super::audit::Event;
use super::factor::pending::Purpose;
use super::passkey::assert::Asserted;
use super::passkey::options::Options;
use super::passkey::party::Party;
use super::passkey::wire::{AssertionReply, Credential};
use super::rules::Level;
use super::service::{Refusal, Service};
use super::token::Token;
use crate::ring_crypto::RingCrypto;
use serde_json::Value;

impl Service {
    /// Options for any passkey of this box kept on the device.
    #[must_use]
    pub fn passkey_options(&self, host: &str, now: u64) -> Option<Value> {
        let party = Party::of(host)?;
        let challenge = self.pending().challenge(Purpose::SignIn, now).ok()?;
        Some(Options::get(&party, &challenge, &[]))
    }

    /// Begin a session from a passkey's answer.
    ///
    /// # Errors
    /// [`Refusal::Wrong`] for anything that does not check out.
    pub fn sign_in_by_passkey(
        &self,
        host: &str,
        reply: &Credential<AssertionReply>,
        address: &str,
        remember: bool,
        now: u64,
    ) -> Result<Token, Refusal> {
        let refused = |name: &str| {
            Event::SecondRefused.record(name, address);
            Refusal::Wrong
        };
        let party = Party::of(host).ok_or(Refusal::Wrong)?;
        let asserted = Asserted::read(&party, reply).ok_or_else(|| refused(""))?;
        if self.pending().take(asserted.challenge(), now) != Some(Purpose::SignIn) {
            return Err(refused(""));
        }
        let stored = self
            .store()
            .rows(|rows| rows.passkey(asserted.id()))
            .ok()
            .flatten();
        let Some(key) = stored else {
            return Err(refused(""));
        };
        let handle = self
            .store()
            .rows(|rows| rows.handle_of(key.id(), key.name()))
            .ok()
            .flatten();
        let serves = self
            .store()
            .rows(|rows| rows.serves(key.id(), party.id()))
            .unwrap_or(false);
        let same_person = serves && handle.is_some() && *asserted.user_handle() == handle;
        let count = asserted.verify(&RingCrypto, &party, key.cose(), key.sign_count(), true);
        let person = self.people().get(key.name()).ok().flatten();
        let (Some(count), Some(person), true) = (count, person, same_person) else {
            return Err(refused(key.name()));
        };
        if let Err(e) = self
            .store()
            .rows(|rows| rows.touch_passkey(key.id(), count, now))
        {
            tracing::error!(error = %e, "counting a passkey's use");
        }
        let token = self
            .store()
            .begin(person.name(), Level::TwoFactor, remember, now)
            .map_err(|e| {
                tracing::error!(error = %e, "writing a session");
                Refusal::Wrong
            })?;
        Event::PasskeySignIn.record(person.name(), address);
        Ok(token)
    }
}
