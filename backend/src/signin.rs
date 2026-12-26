//! Checking a password someone typed, and the pieces lososd needs to ask
//! a loopback HTTP service with one. The rules are `losos-people-core`'s.
//!
//! Signing in to the admin pages is LosOS Login's job (`modules/identity.nix`,
//! `crate::people`). What stays here is for one of the owner's computers
//! (`crate::devices`) and the LosOS Repos requests. **The password must
//! never appear in an argv**, so requests are built as bytes and written to
//! a socket, never handed to `curl -u`.

use base64::Engine;

use crate::setup::Secret;

pub use losos_people_core::account_errors::{Throttled, WrongPassword};
pub use losos_people_core::http_answer::HttpAnswer;
pub use losos_people_core::loopback_url::LoginEndpoint;

/// [`Secret::tried`].
pub(crate) fn validate_candidate(password: &str) -> Result<Secret, String> {
    Secret::tried(password)
}

/// Standard base64 with padding, as RFC 7617 wants it.
#[must_use]
pub fn base64(data: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(data)
}

/// [`HttpAnswer::status_of`].
pub(crate) fn status_code(response: &[u8]) -> Option<u16> {
    HttpAnswer::status_of(response)
}
