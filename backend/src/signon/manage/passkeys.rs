//! Adding and removing passkeys: the registration ceremony's options,
//! then its answer checked and kept under the label the person gave.

use super::super::audit::Event;
use super::super::factor::pending::Purpose;
use super::super::factor::rows::PasskeyRow;
use super::super::passkey::options::{Holder, Options};
use super::super::passkey::party::Party;
use super::super::passkey::register::Registration;
use super::super::passkey::wire::{Attestation, Base64Url, Credential};
use super::super::service::Service;
use super::super::token::Token;
use super::gate::Gate;
use ring::rand::SecureRandom;
use serde_json::Value;

/// The longest label kept, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    Longest,
}

impl Label {
    /// The number.
    #[must_use]
    pub fn chars(self) -> usize {
        match self {
            Self::Longest => 64,
        }
    }

    /// `text` as a label: one line, trimmed and cut, or "Passkey".
    #[must_use]
    pub fn clean(text: &str) -> String {
        let longest = Self::Longest.chars();
        let kept: String = text
            .chars()
            .filter(|c| !c.is_control())
            .take(longest)
            .collect();
        let kept = kept.trim();
        if kept.is_empty() {
            "Passkey".to_owned()
        } else {
            kept.to_owned()
        }
    }
}

impl Service {
    /// Options to add a passkey for the person behind `token` at `host`.
    ///
    /// # Errors
    /// [`Gate::Unavailable`] at an address or when the store fails, or as
    /// [`Service::owner`].
    pub fn begin_passkey(
        &self,
        token: Option<&Token>,
        host: &str,
        now: u64,
    ) -> Result<Value, Gate> {
        let (token, person) = self.owner(token, now)?;
        let party = Party::of(host).ok_or(Gate::Unavailable)?;
        let mut fresh = [0_u8; 16];
        ring::rand::SystemRandom::new()
            .fill(&mut fresh)
            .map_err(|_| Gate::Unavailable)?;
        let (handle, ids) = self
            .store()
            .rows(|rows| {
                let handle = rows.handle_or(person.name(), &fresh)?;
                let ids: Vec<Vec<u8>> = rows
                    .passkeys(person.name())?
                    .into_iter()
                    .map(PasskeyRow::into_id)
                    .collect();
                Ok((handle, ids))
            })
            .map_err(|_| Gate::Unavailable)?;
        let purpose = Purpose::Register {
            digest: token.digest(),
            name: person.name().clone(),
        };
        let challenge = self
            .pending()
            .challenge(purpose, now)
            .map_err(|_| Gate::Unavailable)?;
        let holder = Holder::build()
            .handle(&handle)
            .name(person.name())
            .display_name(person.display_name())
            .done();
        Ok(Options::create(&party, &holder, &challenge, &ids))
    }

    /// Keep the passkey in `reply` under `label`.
    ///
    /// # Errors
    /// [`Gate::Refused`] when the answer does not check out, or as
    /// [`Service::owner`].
    pub fn finish_passkey(
        &self,
        token: Option<&Token>,
        host: &str,
        label: &str,
        reply: &Credential<Attestation>,
        address: &str,
        now: u64,
    ) -> Result<(), Gate> {
        let (token, person) = self.owner(token, now)?;
        let party = Party::of(host).ok_or(Gate::Unavailable)?;
        let key = Registration::check(&party, reply).ok_or(Gate::Refused)?;
        let expected = Purpose::Register {
            digest: token.digest(),
            name: person.name().clone(),
        };
        if self.pending().take(key.challenge(), now) != Some(expected) {
            return Err(Gate::Refused);
        }
        let row = PasskeyRow::build()
            .id(key.id().clone())
            .name(person.name().clone())
            .label(Label::clean(label))
            .cose(key.cose().clone())
            .sign_count(key.sign_count())
            .created(now)
            .used(None)
            .done();
        self.store()
            .rows(|rows| rows.add_passkey(&row))
            .map_err(|_| Gate::Refused)?;
        self.changed(&token, person.name(), address, Event::FactorAdded);
        Ok(())
    }

    /// Remove the passkey with base64url id `id` of the person behind
    /// `token`.
    ///
    /// # Errors
    /// [`Gate::Refused`] when it is not theirs, or as [`Service::owner`].
    pub fn remove_passkey(
        &self,
        token: Option<&Token>,
        id: &str,
        address: &str,
        now: u64,
    ) -> Result<(), Gate> {
        let (token, person) = self.owner(token, now)?;
        let id = Base64Url::decode(id).ok_or(Gate::Refused)?;
        let removed = self
            .store()
            .rows(|rows| rows.remove_passkey(person.name(), &id))
            .map_err(|_| Gate::Unavailable)?;
        if !removed {
            return Err(Gate::Refused);
        }
        self.changed(&token, person.name(), address, Event::FactorRemoved);
        Ok(())
    }
}
