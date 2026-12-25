//! What LosOS Cloud and LosOS Repos answered when asked for a credential of
//! one computer.

use alloc::format;
use alloc::string::{String, ToString};

use serde_json::Value;

/// What a mint came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Minted {
    /// The new credential.
    Credential(String),
    /// The password is not the account's.
    Rejected,
    /// The server's brute-force protection is making the caller wait.
    Throttled,
    /// The server answered something that is neither; the sentence says what.
    Unavailable(String),
}

impl Minted {
    /// LosOS Cloud's answer to `getapppassword`.
    #[must_use]
    pub fn app_password(status: u16, body: &str) -> Minted {
        match status {
            200 => Self::found(
                body,
                "/ocs/data/apppassword",
                "LosOS Cloud answered without an app password.",
            ),
            401 => Minted::Rejected,
            429 => Minted::Throttled,
            code => Minted::Unavailable(format!(
                "LosOS Cloud answered {code} instead of an app password. It may still be starting."
            )),
        }
    }

    /// LosOS Repos's answer to a request for a token.
    #[must_use]
    pub fn token(status: u16, body: &str) -> Minted {
        match status {
            200..=299 => Self::found(body, "/token", "LosOS Repos answered without a token."),
            code => Minted::Unavailable(format!(
                "LosOS Repos answered {code} instead of a token. It may still be starting."
            )),
        }
    }

    /// The text at `pointer` in `body`, or `without` when there is none.
    fn found(body: &str, pointer: &str, without: &str) -> Minted {
        serde_json::from_str::<Value>(body)
            .unwrap_or_default()
            .pointer(pointer)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map_or_else(
                || Minted::Unavailable(without.to_string()),
                |text| Minted::Credential(text.to_string()),
            )
    }
}
