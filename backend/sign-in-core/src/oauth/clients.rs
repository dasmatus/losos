//! The OAuth clients LosOS Login knows, read from a JSON text at start.
//!
//! Each public client signs in with the device code flow and may refresh;
//! the one confidential client (lososd) only asks about tokens. A file
//! that breaks a rule stops the service from starting, naming the client.

use super::client_entry::{Entry, File};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use anyhow::{bail, Context};

/// A grant type a public client may use at the token endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantType {
    /// RFC 8628's device code.
    DeviceCode,
    /// A refresh token, rotated on each use.
    RefreshToken,
    /// RFC 8693: another client's access token (`oauth::exchange`).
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
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(
    get(
        id,
        name,
        scopes,
        access_seconds,
        refresh_seconds,
        secret,
        introspect,
        web_session,
        vouches_for
    ),
    build
)]
pub struct Client {
    id: String,
    name: String,
    grants: Vec<GrantType>,
    scopes: Vec<String>,
    /// How long an access token lasts, in seconds.
    access_seconds: u64,
    /// How long a refresh token lasts; 0 when the client gets none.
    refresh_seconds: u64,
    /// The digest of its secret, for a client that asks about tokens.
    secret: Option<super::digest::Digest>,
    /// Whether it may use the introspection endpoint.
    introspect: bool,
    /// Whether its access token opens a browser session (`oauth::handoff`).
    web_session: bool,
    /// The clients that may trade its access token for one of their own.
    vouches_for: Vec<String>,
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
    /// Check the clients in `text`; `read` gives the text of the digest
    /// file at a path.
    ///
    /// # Errors
    /// When the text is not the file's shape or breaks a rule.
    pub fn parse(
        text: &str,
        read: &impl Fn(&str) -> anyhow::Result<String>,
    ) -> anyhow::Result<Clients> {
        let file: File = serde_json::from_str(text).context("the clients file")?;
        if file.clients().is_empty() {
            bail!("the clients file lists no client");
        }
        let mut list: Vec<Client> = Vec::with_capacity(file.clients().len());
        for entry in file.into_clients() {
            let id = entry.id().clone();
            let client = Entry::check(entry, read).with_context(|| format!("client {id:?}"))?;
            if list.iter().any(|known| known.id == client.id) {
                bail!("client {id:?} is listed twice");
            }
            list.push(client);
        }
        let unknown = |id: &&String| list.iter().all(|known| known.id != **id);
        if let Some(id) = list
            .iter()
            .flat_map(|client| &client.vouches_for)
            .find(unknown)
        {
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
mod tests;
