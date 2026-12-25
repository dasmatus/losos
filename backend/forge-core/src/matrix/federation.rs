//! Where a server's federation API is, and whose token it says one is.

use super::{Exchange, PersonId, ServerName};
use alloc::format;
use alloc::string::{String, ToString};
use serde_json::Value;

/// Why another server's word could not be had.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AskError {
    #[error("{0} did not answer")]
    Unreachable(String),
    #[error("{0} answered with a key it did not have before")]
    KeyChanged(String),
    #[error("{0} gave an answer that is not Matrix's")]
    Garbled(String),
}

/// The addresses asked, and what their answers mean.
pub struct Federation;

impl Federation {
    /// Where a server says its federation API is.
    #[must_use]
    pub fn well_known(server: &str) -> String {
        format!("https://{server}/.well-known/matrix/server")
    }

    /// The API of a server whose name carries a port, which needs no
    /// asking.
    #[must_use]
    pub fn named(server: &str) -> Option<String> {
        server.contains(':').then(|| format!("https://{server}"))
    }

    /// The API of any other server: where its [`Federation::well_known`]
    /// answer says, or port 8448.
    #[must_use]
    pub fn found(server: &str, answer: Option<&(u16, Value)>) -> String {
        let delegated = match answer {
            Some((200, body)) => body.get("m.server").and_then(Value::as_str),
            _ => None,
        };
        match delegated.filter(|to| ServerName::is_ok(to)) {
            Some(to) if to.contains(':') => format!("https://{to}"),
            Some(to) => format!("https://{to}:8448"),
            None => format!("https://{server}:8448"),
        }
    }

    /// The question whose OpenID token `token` is, below the API at `base`.
    #[must_use]
    pub fn whose(base: &str, token: &str) -> String {
        format!(
            "{base}/_matrix/federation/v1/openid/userinfo?access_token={}",
            Exchange::encode(token)
        )
    }

    /// The user ID the answer names, always one on `server`. `Ok(None)`:
    /// it does not know the token (expired, made up, or for another).
    ///
    /// # Errors
    /// When the answer names nobody at all.
    pub fn vouched(server: &str, status: u16, body: &Value) -> Result<Option<String>, AskError> {
        if status != 200 {
            return Ok(None);
        }
        let sub = body
            .get("sub")
            .and_then(Value::as_str)
            .ok_or_else(|| AskError::Garbled(server.into()))?;
        Ok(PersonId::split(sub)
            .filter(|(_, theirs)| theirs.eq_ignore_ascii_case(server))
            .map(|_| sub.to_string()))
    }
}

#[cfg(test)]
mod tests;
