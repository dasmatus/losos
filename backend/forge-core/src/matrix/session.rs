//! A person from another box asking to sign in.

use super::ServerName;
use crate::access::Refusal;
use alloc::format;
use alloc::string::String;
use serde::Deserialize;

/// What they send.
#[derive(Debug, Clone, Deserialize)]
pub struct NewSession {
    /// The OpenID token the person's own box gave them.
    pub access_token: String,
    /// Their homeserver, which made it.
    pub matrix_server_name: String,
    /// What they are called there, to show beside their address.
    #[serde(default)]
    pub display_name: String,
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
mod tests {
    use super::*;

    fn asks(server: &str, token: &str) -> NewSession {
        NewSession {
            access_token: token.into(),
            matrix_server_name: server.into(),
            display_name: format!("  {}  ", "é".repeat(80)),
        }
    }

    #[test]
    fn only_another_boxs_server_is_asked() {
        let own = Some("mattbox.local");
        let server = |name: &str, token: &str| asks(name, token).server(own);
        assert_eq!(
            server(" KitchenBox.local ", "t"),
            Ok("kitchenbox.local".into())
        );
        assert_eq!(
            server("MattBox.local", "t"),
            Err(Refusal::bad(
                "That is this box's own chat server: sign in here instead."
            ))
        );
        assert_eq!(
            server("a/b", "t"),
            Err(Refusal::bad("That is not a chat server's name."))
        );
        let missing = Err(Refusal::bad("The token is missing."));
        assert_eq!(server("kitchenbox.local", ""), missing);
        assert_eq!(server("kitchenbox.local", &"t".repeat(513)), missing);
    }

    #[test]
    fn a_shown_name_is_trimmed_and_short() {
        assert_eq!(asks("a", "t").shown_name(), "é".repeat(64));
        assert_eq!(NewSession::not_vouched("a").status, 401);
    }
}
