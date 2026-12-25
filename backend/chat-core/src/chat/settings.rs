//! How the box runs chat, from the values `modules/chat.nix` sets.

use alloc::string::{String, ToString};

use serde_json::{json, Value};

/// How the box runs chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// `host:port` of Synapse on loopback.
    pub homeserver: String,
    /// The part after the colon in every user ID.
    pub server_name: String,
    /// `host:port` of LosOS Login on loopback.
    pub login: String,
    /// Whether other servers may reach this one.
    pub federation: bool,
}

impl Settings {
    /// Whether the homeserver's address is one lososd may ask: it hands the
    /// service's token to it.
    #[must_use]
    pub fn is_loopback(homeserver: &str) -> bool {
        homeserver.starts_with("127.")
    }

    /// The settings as the environment writes them; `login` and
    /// `federation` may be missing.
    #[must_use]
    pub fn from_values(
        homeserver: &str,
        server_name: &str,
        login: Option<String>,
        federation: Option<&str>,
    ) -> Self {
        Self {
            homeserver: homeserver.to_string(),
            server_name: server_name.trim().to_string(),
            login: login.unwrap_or_else(|| "127.0.0.1:9091".to_string()),
            federation: federation == Some("1"),
        }
    }

    /// What `GET /api/chat` says, with whether the homeserver answers.
    #[must_use]
    pub fn view(&self, up: bool) -> Value {
        json!({
            "available": up,
            "reason": if up { "up" } else { "starting" },
            "serverName": self.server_name,
            "federation": self.federation,
        })
    }

    /// What `GET /api/chat` says on a box without chat.
    #[must_use]
    pub fn off() -> Value {
        json!({ "available": false, "reason": "off" })
    }
}

#[cfg(test)]
mod tests {
    use super::{json, Settings};

    #[test]
    fn what_is_missing_has_its_default() {
        let settings = Settings::from_values("127.0.0.1:8008", " box.local\n", None, None);
        assert_eq!(settings.server_name, "box.local");
        assert_eq!(settings.login, "127.0.0.1:9091");
        assert!(!settings.federation);
        assert!(Settings::is_loopback(&settings.homeserver));
        assert!(!Settings::is_loopback("192.168.1.2:8008"));
        assert_eq!(
            settings.view(false),
            json!({ "available": false, "reason": "starting",
                    "serverName": "box.local", "federation": false })
        );
    }
}
