//! A person from another box asking to sign in.

use super::ServerName;
use crate::access::Refusal;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// What they send.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get(access_token))]
pub struct NewSession {
    /// The OpenID token the person's own box gave them.
    access_token: String,
    /// Their homeserver, which made it.
    matrix_server_name: String,
    /// What they are called there, to show beside their address.
    #[serde(default)]
    display_name: String,
}

impl NewSession {
    /// The server to ask about the token. `own` is this box's own chat
    /// server, whose people sign in with LosOS Login.
    ///
    /// # Errors
    /// When the server is no other box's, or there is no token to ask about.
    pub fn server(&self, own: Option<&str>) -> Result<String, Refusal> {
        let server = self.matrix_server_name.trim().to_ascii_lowercase();
        if !ServerName::is_ok(&server) {
            return Err(Refusal::bad("That is not a chat server's name."));
        }
        if own == Some(server.as_str()) {
            return Err(Refusal::bad(
                "That is this box's own chat server: sign in here instead.",
            ));
        }
        if self.access_token.is_empty() || self.access_token.len() > 512 {
            return Err(Refusal::bad("The token is missing."));
        }
        Ok(server)
    }

    /// The name to show, 64 characters of it at most.
    #[must_use]
    pub fn shown_name(&self) -> String {
        self.display_name.trim().chars().take(64).collect()
    }

    /// The answer when `server` does not know the token.
    #[must_use]
    pub fn not_vouched(server: &str) -> Refusal {
        Refusal::sign_in(format!(
            "{server} does not vouch for this sign-in. Start again from your own box."
        ))
    }
}

#[cfg(test)]
mod tests;
