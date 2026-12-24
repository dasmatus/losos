//! The OAuth clients LosOS Login knows, read from a JSON file at start.
//!
//! Each public client signs in with the device code flow and may refresh;
//! the one confidential client (lososd) only asks about tokens. A file
//! that breaks a rule stops the service from starting, naming the client.

use super::client_entry::{Entry, File};
use anyhow::{bail, Context};
use std::path::Path;

/// A grant type a public client may use at the token endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantType {
    /// RFC 8628's device code.
    DeviceCode,
    /// A refresh token, rotated on each use.
    RefreshToken,
    /// RFC 8693: another client's access token ([`super::exchange`]).
    Exchange,
}

impl GrantType {
    /// The name OAuth uses for it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DeviceCode => "urn:ietf:params:oauth:grant-type:device_code",
            Self::RefreshToken => "refresh_token",
            Self::Exchange => "urn:ietf:params:oauth:grant-type:token-exchange",
        }
    }

    /// The grant type called `name`, if it is one.
    #[must_use]
    pub fn parse(name: &str) -> Option<GrantType> {
        [Self::DeviceCode, Self::RefreshToken, Self::Exchange]
            .into_iter()
            .find(|grant| grant.as_str() == name)
    }
}

/// One client as the service uses it.
#[derive(Debug, Clone)]
pub struct Client {
    pub id: String,
    pub name: String,
    pub grants: Vec<GrantType>,
    pub scopes: Vec<String>,
    /// How long an access token lasts, in seconds.
    pub access_seconds: u64,
    /// How long a refresh token lasts; 0 when the client gets none.
    pub refresh_seconds: u64,
    /// The digest of its secret, for a client that asks about tokens.
    pub secret: Option<super::digest::Digest>,
    /// Whether it may use the introspection endpoint.
    pub introspect: bool,
    /// Whether its access token opens a browser session ([`super::handoff`]).
    pub web_session: bool,
    /// The clients that may trade its access token for one of their own.
    pub vouches_for: Vec<String>,
}

impl Client {
    /// Whether the client may use `grant`.
    #[must_use]
    pub fn allows(&self, grant: GrantType) -> bool {
        self.grants.contains(&grant)
    }
}

/// Every client, checked.
#[derive(Debug, Clone, Default)]
pub struct Clients {
    list: Vec<Client>,
}

impl Clients {
    /// Read and check the file at `path`.
    ///
    /// # Errors
    /// When the file cannot be read or parsed, or breaks a rule.
    pub fn load(path: &Path) -> anyhow::Result<Clients> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading the clients file {}", path.display()))?;
        Self::parse(&text)
    }

    /// Check the clients in `text`, reading each secret's digest file.
    ///
    /// # Errors
    /// When the text is not the file's shape or breaks a rule.
    pub fn parse(text: &str) -> anyhow::Result<Clients> {
        let file: File = serde_json::from_str(text).context("the clients file")?;
        if file.clients.is_empty() {
            bail!("the clients file lists no client");
        }
        let mut list: Vec<Client> = Vec::with_capacity(file.clients.len());
        for entry in file.clients {
            let id = entry.id.clone();
            let client = Entry::check(entry).with_context(|| format!("client {id:?}"))?;
            if list.iter().any(|known| known.id == client.id) {
                bail!("client {id:?} is listed twice");
            }
            list.push(client);
        }
        let unknown = |id: &&String| list.iter().all(|known| known.id != **id);
        if let Some(id) = list.iter().flat_map(|c| &c.vouches_for).find(unknown) {
            bail!("a client vouches for {id:?}, which is not listed");
        }
        Ok(Clients { list })
    }

    /// The client called `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Client> {
        self.list.iter().find(|client| client.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::{Clients, GrantType};
    use serde_json::json;

    fn terminal() -> serde_json::Value {
        json!({ "id": "losos-tui", "name": "LosOS terminal",
            "grants": ["urn:ietf:params:oauth:grant-type:device_code", "refresh_token"],
            "scopes": ["openid", "offline_access"],
            "access_seconds": 3600, "refresh_seconds": 2_592_000 })
    }

    fn parse(clients: &[serde_json::Value]) -> anyhow::Result<Clients> {
        Clients::parse(&json!({ "clients": clients }).to_string())
    }

    #[test]
    fn a_public_client_parses() {
        let clients = parse(&[terminal()]).expect("valid");
        let tui = clients.get("losos-tui").expect("listed");
        assert!(tui.allows(GrantType::RefreshToken) && !tui.introspect);
        assert_eq!((tui.access_seconds, tui.refresh_seconds), (3600, 2_592_000));
        assert!(clients.get("lososd").is_none());
    }

    #[test]
    fn a_file_that_breaks_a_rule_is_refused() {
        let with = |key: &str, value: serde_json::Value| {
            let mut client = terminal();
            client[key] = value;
            client
        };
        let broken = [
            vec![],
            vec![terminal(), terminal()],
            vec![with("id", json!("Losos TUI"))],
            vec![with("grants", json!(["password"]))],
            vec![with("grants", json!(["refresh_token"]))],
            vec![with("scopes", json!(["openid"]))],
            vec![with("access_seconds", json!(10))],
            vec![with("refresh_seconds", json!(10))],
            vec![with("secret_digest_file", json!("/x"))],
            vec![with("colour", json!("red"))],
            vec![with("vouches_for", json!(["losos-companion"]))],
            vec![json!({ "id": "lososd", "name": "lososd", "introspect": true })],
        ];
        for clients in broken {
            assert!(parse(&clients).is_err(), "{clients:?}");
        }
    }
}
