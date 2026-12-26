//! Why a request was turned away.

use alloc::string::String;

/// Why a request was turned away before anyone it could be sealed to was
/// known. Each answers as plain JSON, `{"error": message}`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("this is not a message for this server's key")]
    NotForThisHost,
    #[error("the request was not signed by a GPG key seeded on this server")]
    Unsigned,
    #[error("the request is not shaped like a terminal call: {0}")]
    Malformed(String),
    #[error("the request was made for another server's key")]
    WrongHost,
    #[error("the request's clock is more than five minutes from this server's")]
    Stale,
    #[error("this request was already answered")]
    Replayed,
    #[error("the access token is not valid for this key")]
    Token,
    #[error("this token is read only")]
    Scope,
    #[error("a terminal token cannot reach this path")]
    Path,
}

impl Refusal {
    /// The HTTP status the contract gives it.
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Refusal::NotForThisHost | Refusal::Malformed(_) | Refusal::WrongHost => 400,
            Refusal::Unsigned | Refusal::Stale | Refusal::Token => 401,
            Refusal::Scope | Refusal::Path => 403,
            Refusal::Replayed => 409,
        }
    }
}
