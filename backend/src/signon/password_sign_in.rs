//! Signing in with a name and a password, held to the throttle.

use super::audit::Event;
use super::rules::Level;
use super::service::{Refusal, Service};
use super::throttle::Key;
use super::token::Token;

/// Where a sign-in comes from: the address, and the cookie of a browser
/// that may be known ([`super::known_browsers`]).
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Origin<'a> {
    address: &'a str,
    browser: Option<&'a Token>,
}

impl<'a> From<&'a str> for Origin<'a> {
    fn from(address: &'a str) -> Origin<'a> {
        Origin {
            address,
            browser: None,
        }
    }
}

impl Service {
    /// Check `name` and `password` from `origin`, and begin a session.
    ///
    /// # Errors
    /// [`Refusal`] for a wrong password or a ban, or [`Refusal::Wrong`]
    /// after logging a file that could not be read or written.
    pub fn sign_in<'a>(
        &self,
        name: &'a str,
        password: &str,
        origin: impl Into<Origin<'a>>,
        remember: bool,
        now: u64,
    ) -> Result<Token, Refusal> {
        let Origin { address, browser } = origin.into();
        let known = browser
            .filter(|browser| {
                self.store()
                    .knows_browser(browser, name, now)
                    .unwrap_or(false)
            })
            .map(Token::digest);
        let keys = known.as_deref().map_or_else(
            || vec![Key::Name(name), Key::Address(address)],
            |digest| vec![Key::Browser(digest)],
        );
        if self.throttle().banned(&keys, now) {
            Event::WhileBanned.record(name, address);
            return Err(Refusal::Banned);
        }
        let found = self.people().with_hash(name).unwrap_or_else(|e| {
            tracing::error!(error = %e, "reading the people file");
            None
        });
        let right = crate::signin::validate_candidate(password).is_ok_and(|secret| {
            self.password_matches(found.as_ref().map(|(_, h)| h.as_str()), &secret)
        });
        if !right || found.is_none() {
            let event = if self.throttle().fail(&keys, now) {
                Event::Banned
            } else {
                Event::Refused
            };
            event.record(name, address);
            return Err(Refusal::Wrong);
        }
        if let Some(digest) = &known {
            self.throttle().succeed(Key::Browser(digest));
        }
        let token = self
            .store()
            .begin(name, Level::OneFactor, remember, now)
            .map_err(|e| {
                tracing::error!(error = %e, "writing a session");
                Refusal::Wrong
            })?;
        Event::SignedIn.record(name, address);
        Ok(token)
    }
}
