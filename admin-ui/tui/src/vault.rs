//! The two kinds of item this client keeps, over the [`Keychain`]
//! interface. docs/terminal-access.md, "What the client keeps, and where".

mod hosts;

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::keychain::Keychain;
use crate::problem::Result;

const SERVICE: &str = "losos";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HostKind {
    Box,
    Edge,
}

impl HostKind {
    /// The word on screen: "box" or "edge".
    #[must_use]
    pub fn word(self) -> String {
        crate::i18n::t(match self {
            HostKind::Box => "tui.kind.box",
            HostKind::Edge => "tui.kind.edge",
        })
    }
}

/// The secret of a `kind=host` item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(
        url,
        fingerprint,
        public_key,
        token,
        key_fingerprint,
        tls_pin,
        edge_url,
        access_token,
        refresh_token,
        expires_at
    ),
    copy(kind),
    set(url, edge_url, access_token, refresh_token, expires_at),
    edit(kind),
    take(url, tls_pin),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct HostRecord {
    url: String,
    kind: HostKind,
    /// The host key's fingerprint, 40 hex, upper case. Pinned on first login.
    fingerprint: String,
    /// The host key's armoured public half, as served at login.
    public_key: String,
    token: String,
    /// Which of the user's keys (`kind=gpg-key`) signs for this host.
    key_fingerprint: String,
    /// The SHA-256 of the TLS certificate the host showed at login, hex,
    /// when no public authority vouched for it: a box's own self-signed
    /// certificate. Absent for a host with a certificate the web trusts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tls_pin: Option<String>,
    /// Where a box is reached away from its LAN, through its edge, when it
    /// named one at login (`edgeUrl`, losos.access.throughEdge): an
    /// `https://` address with a certificate the web trusts. The host key
    /// pinned above is what every call through it is sealed to, so the
    /// edge carries calls without reading them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    edge_url: Option<String>,
    /// `LosOS` Login's access token, when this box was signed in that way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    access_token: Option<String>,
    /// The refresh token that goes with it. `LosOS` Login rotates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    /// When the access token runs out, Unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expires_at: Option<i64>,
}

impl HostRecord {
    /// A box signed in through `LosOS` Login.
    #[must_use]
    pub fn login_session(&self) -> bool {
        self.kind == HostKind::Box && self.access_token.is_some() && self.refresh_token.is_some()
    }

    /// A box still holding the access-token sign-in from before `LosOS` Login.
    #[must_use]
    pub fn legacy_box(&self) -> bool {
        self.kind == HostKind::Box && !self.login_session() && self.token.starts_with("losos_pat_")
    }
}

/// One spelling per host: scheme and host lower case, no trailing slash, no
/// default port. A bare name gets `https://`.
/// # Errors
/// When `raw` is not a URL with a host.
pub fn normalize_url(raw: &str) -> std::result::Result<String, String> {
    let trimmed = raw.trim();
    let has_scheme = trimmed.split_once("://").is_some_and(|(s, _)| {
        !s.is_empty()
            && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    let with_scheme = if has_scheme {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let url = url::Url::parse(&with_scheme).map_err(|e| e.to_string())?;
    if url.scheme() != "https" && url.scheme() != "http" {
        return Err(format!("{}: is not http or https", url.scheme()));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("a URL with a user name or password".into());
    }
    let host = url.host_str().ok_or("a URL without a host")?;
    let port = url.port().map_or_default(|p| format!(":{p}"));
    let path = url.path().trim_end_matches('/');
    Ok(format!("{}://{host}{port}{path}", url.scheme()))
}

/// The host part of a stored URL, for titles: `https://box.local` -> `box.local`.
#[must_use]
pub fn host_name(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| url.to_string())
}

#[derive(Clone)]
pub struct Vault {
    keychain: Arc<dyn Keychain + Send + Sync>,
}

impl Vault {
    pub fn new(keychain: Arc<dyn Keychain + Send + Sync>) -> Vault {
        Vault { keychain }
    }

    #[must_use]
    pub fn keychain(&self) -> &dyn Keychain {
        &*self.keychain
    }

    /// # Errors
    /// When the keychain refuses the item.
    pub fn put_key(&self, fingerprint: &str, armored: &str, label: &str) -> Result<()> {
        self.keychain.store(
            &[
                ("service", SERVICE),
                ("kind", "gpg-key"),
                ("fingerprint", fingerprint),
            ],
            label,
            armored,
        )
    }

    /// # Errors
    /// When the keychain cannot be read.
    pub fn get_key(&self, fingerprint: &str) -> Result<Option<String>> {
        self.keychain.lookup(&[
            ("service", SERVICE),
            ("kind", "gpg-key"),
            ("fingerprint", fingerprint),
        ])
    }

    /// Every stored key, armoured.
    /// # Errors
    /// When the keychain cannot be read.
    pub fn list_keys(&self) -> Result<Vec<String>> {
        Ok(self
            .keychain
            .search(&[("service", SERVICE), ("kind", "gpg-key")])?
            .into_iter()
            .map(crate::keychain::Item::into_secret)
            .filter(|s| s.contains("BEGIN PGP PRIVATE KEY BLOCK"))
            .collect())
    }

    /// # Errors
    /// When the keychain refuses to clear the item.
    pub fn remove_key(&self, fingerprint: &str) -> Result<()> {
        self.keychain.clear(&[
            ("service", SERVICE),
            ("kind", "gpg-key"),
            ("fingerprint", fingerprint),
        ])
    }
}

/// "ABCD EF01 2345 ..." for reading aloud and comparing by eye.
#[must_use]
pub fn group_fingerprint(fingerprint: &str) -> String {
    let clean: Vec<char> = fingerprint
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    clean
        .chunks(4)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub fn same_fingerprint(a: &str, b: &str) -> bool {
    let clean = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c.to_ascii_uppercase())
            .collect()
    };
    clean(a) == clean(b)
}

#[cfg(test)]
mod tests;
