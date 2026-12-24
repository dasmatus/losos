//! Terminal access: the box's half of `losos`, the terminal client
//! (`docs/terminal-access.md`).
//!
//! Three things live here. The box's own `OpenPGP` key, made on first start
//! under `$LOSOS_ACCESS_DIR` (`/var/lib/losos/access`, persisted through
//! `/var`), which every request is encrypted to and every answer is signed
//! with. The owner's seeded GPG keys, read from `$LOSOS_ACCESS_KEYS_FILE`,
//! which `modules/daemon.nix` writes from `losos.access.gpgKeys`: the
//! installer put them there, and nothing on the running box can add one,
//! because a web session that could add a key could also make a token for
//! it. And the tokens, made and revoked by the web UI.
//!
//! A call that opens, verifies and authenticates is run against this
//! daemon's own loopback API with the admin token, exactly as the web UI's
//! request would be, so every route the web UI has is a route the terminal
//! has, with the same checks, and nothing here repeats a handler. A token
//! made by a person signed in through LosOS Login carries their name, and the
//! call says so (`X-Losos-As`), so it gets that person's sections and no
//! more; a token made with the spare key runs as the spare key. What a
//! token may not reach is decided before that: nothing outside `/api/`,
//! and none of `/api/access` (a token cannot mint, list or revoke tokens)
//! or `/api/setup`.

use std::path::PathBuf;

mod hop;
mod hop_answer;
pub(crate) use hop::{Hop, RawCall};
pub(crate) use hop_answer::RawAnswer;

use losos_access::{HostKey, Keyring, Opened, Refusal, Replay, Tokens};

/// Where the host key and the token file live.
const DEFAULT_DIR: &str = "/var/lib/losos/access";
/// What `modules/daemon.nix` writes the seeded keys to.
const DEFAULT_KEYS_FILE: &str = "/etc/losos/access-keys.asc";
/// The largest envelope accepted. An apply body or a widget fits; a picture
/// does not, and has no business in a terminal call.
pub const MAX_ENVELOPE_BYTES: usize = 1 << 20;
/// The paths a token reaches, and the ones it never does.
const ALLOWED: [&str; 1] = ["/api/"];
const FORBIDDEN: [&str; 2] = ["/api/access", "/api/setup"];

/// The box's terminal-access state, or why there is none.
pub enum Access {
    Ready(Box<Ready>),
    /// The host key could not be read or made, or a seeded key does not
    /// parse. The web UI and the terminal both show the sentence; the rest
    /// of the daemon carries on.
    Broken(String),
}

pub struct Ready {
    pub host: HostKey,
    pub ring: Keyring,
    pub tokens: Tokens,
    pub replay: Replay,
    /// Where the client reaches the box away from its LAN, through the
    /// edge, when the tunnel lets the terminal's routes through
    /// (`LOSOS_ACCESS_EDGE_URL`, losos.access.throughEdge).
    pub edge_url: Option<String>,
}

impl Access {
    pub fn from_env() -> Access {
        let dir = std::env::var_os("LOSOS_ACCESS_DIR")
            .map_or_else(|| PathBuf::from(DEFAULT_DIR), PathBuf::from);
        let keys = std::env::var_os("LOSOS_ACCESS_KEYS_FILE")
            .map_or_else(|| PathBuf::from(DEFAULT_KEYS_FILE), PathBuf::from);
        let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        let user_id = format!("LosOS box {}", hostname.trim());
        let host = match HostKey::load_or_create(&dir.join("host-key.asc"), &user_id) {
            Ok(h) => h,
            Err(e) => {
                tracing::error!(error = %e, "terminal access is off: no host key");
                return Access::Broken(format!("this box has no terminal key: {e}"));
            }
        };
        let ring = match Keyring::load(&keys) {
            Ok(r) => r,
            Err(e) => {
                tracing::error!(error = %e, "terminal access is off: a seeded GPG key is unusable");
                return Access::Broken(format!("a seeded GPG key is unusable: {e}"));
            }
        };
        tracing::info!(
            fingerprint = host.fingerprint(),
            seeded = ring.keys().len(),
            "terminal access ready"
        );
        Access::Ready(Box::new(Ready {
            host,
            ring,
            tokens: Tokens::new(dir.join("tokens.json")),
            replay: Replay::default(),
            edge_url: std::env::var("LOSOS_ACCESS_EDGE_URL")
                .ok()
                .filter(|url| url.starts_with("https://")),
        }))
    }
}

/// The checks after the envelope opened: the token, its scope, the path.
/// Answers the token, whose id goes on the audit line and whose owner the
/// call runs as.
/// # Errors
/// With the [`Refusal`] that stops the call.
pub fn authorize(
    ready: &Ready,
    opened: &Opened,
    now: i64,
) -> Result<losos_access::TokenView, Refusal> {
    let r = &opened.request;
    let token = ready
        .tokens
        .authenticate(&r.token, &opened.signer.fingerprint, &r.method, now)?;
    if !losos_access::path_allowed(&r.path, &ALLOWED, &FORBIDDEN) {
        return Err(Refusal::Path);
    }
    if !matches!(r.method.as_str(), "GET" | "POST" | "PUT" | "DELETE") {
        return Err(Refusal::Malformed(format!("method {}", r.method)));
    }
    Ok(token)
}

/// What the inner call answered.
pub struct Inner {
    pub status: u16,
    pub body: serde_json::Value,
}

/// Run one call against this daemon's own API on `port`, as the web UI
/// would: the admin token in the header, `remote` as the address the
/// throttle and the audit log see, and `person`, when the token has an
/// owner, as the one the call runs as.
pub(crate) fn forward(
    port: u16,
    admin_token: &str,
    remote: &str,
    person: Option<&str>,
    method: &str,
    path: &str,
    body: &serde_json::Value,
) -> std::io::Result<Inner> {
    // A string body goes as raw text: `/api/apply` takes Nix, not JSON, and
    // the web UI sends it as text/plain. Everything else is JSON.
    let (payload, content_type) = match body {
        serde_json::Value::Null => (Vec::new(), None),
        serde_json::Value::String(text) => (text.as_bytes().to_vec(), Some("text/plain")),
        other => (serde_json::to_vec(other)?, Some("application/json")),
    };
    let hop = Hop {
        port,
        admin_token: Some(admin_token),
        remote,
        person,
        passed: &[],
        terminal: true,
    };
    let call = RawCall {
        method,
        path,
        content_type,
        payload: &payload,
    };
    let raw = hop.send(&call)?;
    Ok(Inner {
        status: raw.status,
        body: raw.json_or_text(),
    })
}

/// `GET /api/access` for the web UI.
/// # Errors
/// When the token file cannot be read.
pub fn overview(ready: &Ready) -> anyhow::Result<serde_json::Value> {
    let keys: Vec<_> = ready
        .ring
        .keys()
        .iter()
        .map(|k| {
            serde_json::json!({
                "fingerprint": k.fingerprint,
                "userIds": k.user_ids,
                "created": k.created,
            })
        })
        .collect();
    Ok(serde_json::json!({
        "hostKey": { "fingerprint": ready.host.fingerprint() },
        "keys": keys,
        "tokens": ready.tokens.list()?,
    }))
}

#[cfg(test)]
mod hop_tests;
#[cfg(test)]
mod tests;
