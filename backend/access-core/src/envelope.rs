//! Whether a sealed call that decrypted and verified is of this version,
//! for this server, fresh and new. Sealing and opening, and the JSON itself,
//! are `losos-access`'s.

use alloc::format;

mod refusal;
mod replay;

pub use refusal::Refusal;
pub use replay::NonceWindow;

/// The two spans of time a request is held to, in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    /// How far a request's `ts` may be from the server's clock.
    Skew,
    /// How long a nonce is remembered: twice the skew, so a request cannot
    /// be replayed while its `ts` still passes.
    Replay,
}

impl Span {
    #[must_use]
    pub const fn secs(self) -> i64 {
        match self {
            Span::Skew => 300,
            Span::Replay => 2 * Span::Skew.secs(),
        }
    }
}

/// What a request says of itself, apart from what it asks for.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Claims<'a> {
    version: u32,
    /// The fingerprint of the server's key the client pinned.
    host: &'a str,
    /// When it was sent, by the client's clock.
    sent: i64,
    nonce: &'a str,
}

impl Claims<'_> {
    /// The one version of the envelope's contents, both ways.
    #[must_use]
    pub const fn current_version() -> u32 {
        1
    }

    /// Holds the request to the rules at `now`, for the server whose key is
    /// `host`: its version, its server, its clock and its nonce's shape.
    ///
    /// # Errors
    /// Why the call was refused.
    pub fn check(&self, host: &str, now: i64) -> Result<(), Refusal> {
        if self.version != Self::current_version() {
            return Err(Refusal::Malformed(format!("version {}", self.version)));
        }
        if !self.host.eq_ignore_ascii_case(host) {
            return Err(Refusal::WrongHost);
        }
        if (self.sent - now).abs() > Span::Skew.secs() {
            return Err(Refusal::Stale);
        }
        if self.nonce.len() != 32 || !self.nonce.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Refusal::Malformed(
                "the nonce is not 32 hex characters".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
