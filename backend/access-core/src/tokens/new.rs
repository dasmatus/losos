//! What a person asks for when they make a token, and why it is refused.

use alloc::format;
use alloc::string::{String, ToString};

use super::{Limit, Scope, TokenRecord};

/// Why a token was not made or not found.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TokenRefusal {
    /// The request is wrong: the web UI shows the sentence (400).
    #[error("{0}")]
    Invalid(String),
    /// [`Limit::Tokens`] already (409).
    #[error("there are already {} tokens; revoke one first", Limit::Tokens.count())]
    Full,
    /// No token with that id (404).
    #[error("no token has that id")]
    NotFound,
}

/// What is asked for: a token called `name` for the seeded key
/// `fingerprint`, acting as `owner` when it is set.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(fingerprint), build)]
pub struct NewToken<'a> {
    name: &'a str,
    fingerprint: &'a str,
    scope: Scope,
    expires_in_days: Option<u32>,
    owner: Option<&'a str>,
}

/// A [`NewToken`] that may be made: its name trimmed, its fingerprint the
/// seeded key's own.
#[derive(Debug, Clone, Copy)]
pub struct CheckedToken<'a>(NewToken<'a>);

impl<'a> NewToken<'a> {
    /// Holds the request to the rules. `seeded` is the fingerprint of the
    /// seeded key it names, when there is one.
    ///
    /// # Errors
    /// [`TokenRefusal::Invalid`], with the sentence to show.
    pub fn check(self, seeded: Option<&'a str>) -> Result<CheckedToken<'a>, TokenRefusal> {
        let most = Limit::NameChars.count();
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > most {
            return Err(TokenRefusal::Invalid(format!(
                "a token's name is 1 to {most} characters"
            )));
        }
        if name.chars().any(char::is_control) {
            return Err(TokenRefusal::Invalid(
                "a token's name cannot hold control characters".into(),
            ));
        }
        let fingerprint = seeded
            .ok_or_else(|| TokenRefusal::Invalid("that GPG key was not seeded here".into()))?;
        if self
            .expires_in_days
            .is_some_and(|days| days == 0 || days > 3660)
        {
            return Err(TokenRefusal::Invalid(
                "a token expires after 1 to 3660 days, or never".into(),
            ));
        }
        Ok(CheckedToken(NewToken {
            name,
            fingerprint,
            ..self
        }))
    }
}

impl CheckedToken<'_> {
    /// The record of the token `id`, made at `now`, whose text hashes to
    /// `sha256`.
    pub(super) fn record(&self, id: String, sha256: String, now: i64) -> TokenRecord {
        TokenRecord::build()
            .id(id)
            .name(self.0.name.to_string())
            .fingerprint(self.0.fingerprint.to_string())
            .scope(self.0.scope)
            .created(now)
            .expires(
                self.0
                    .expires_in_days
                    .map(|days| now + i64::from(days) * 86_400),
            )
            .last_used(None)
            .sha256(sha256)
            .owner(self.0.owner.map(str::to_string))
            .done()
    }
}
