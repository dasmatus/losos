//! Adding an authenticator app: a new secret is shown (as text and as an
//! `otpauth://` address for a QR code), held in memory, and kept, sealed,
//! only once the app's first code matches it.

use super::super::audit::Event;
use super::super::factor::totp::Totp;
use super::super::service::Service;
use super::super::token::Token;
use super::gate::Gate;
use crate::ring_crypto::RingCrypto;

/// A secret to type into an app, or to scan.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct NewApp {
    secret: String,
    uri: String,
}

impl Service {
    /// Make a secret for the person behind `token`, opened at `host`.
    ///
    /// # Errors
    /// [`Gate::Unavailable`] without a sealing key, or as [`Service::owner`].
    pub fn begin_app(&self, token: Option<&Token>, host: &str, now: u64) -> Result<NewApp, Gate> {
        let (_, person) = self.owner(token, now)?;
        if self.seal().is_none() {
            return Err(Gate::Unavailable);
        }
        let app = Totp::fresh(&RingCrypto).map_err(|_| Gate::Unavailable)?;
        let shown = NewApp {
            secret: app.base32(),
            uri: app.uri(person.name(), host),
        };
        self.pending().hold_app(person.name(), app, now);
        Ok(shown)
    }

    /// Keep the app held for the person behind `token` once `code` is
    /// one of its codes; it replaces an app they had.
    ///
    /// # Errors
    /// [`Gate::Refused`] for a wrong code or nothing held.
    pub fn confirm_app(
        &self,
        token: Option<&Token>,
        code: &str,
        address: &str,
        now: u64,
    ) -> Result<(), Gate> {
        let (token, person) = self.owner(token, now)?;
        let app = self
            .pending()
            .held_app(person.name(), now)
            .ok_or(Gate::Refused)?;
        let step = app.check(code, now, None).ok_or(Gate::Refused)?;
        let seal = self.seal().as_ref().ok_or(Gate::Unavailable)?;
        let sealed = seal
            .seal(person.name(), app.bytes())
            .map_err(|_| Gate::Unavailable)?;
        self.store()
            .rows(|rows| rows.put_app(person.name(), &sealed, step, now))
            .map_err(|_| Gate::Unavailable)?;
        self.pending().drop_app(person.name());
        self.changed(&token, person.name(), address, Event::FactorAdded);
        Ok(())
    }

    /// Remove the app of the person behind `token`.
    ///
    /// # Errors
    /// [`Gate::Refused`] when they have none, or as [`Service::owner`].
    pub fn remove_app(&self, token: Option<&Token>, address: &str, now: u64) -> Result<(), Gate> {
        let (token, person) = self.owner(token, now)?;
        let removed = self
            .store()
            .rows(|rows| rows.remove_app(person.name()))
            .map_err(|_| Gate::Unavailable)?;
        if !removed {
            return Err(Gate::Refused);
        }
        self.changed(&token, person.name(), address, Event::FactorRemoved);
        Ok(())
    }
}
