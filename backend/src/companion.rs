//! The LosOS companion's sign-in: OAuth access tokens from LosOS Login.
//!
//! `losos agents install` signs the companion in with the device code flow
//! (RFC 8628) as the public client [`COMPANION_CLIENT_ID`]: the person
//! approves it in their browser on LosOS Login, with their password, their
//! second factor when they have one, and a consent page. The AI tools then
//! call the box with `Authorization: Bearer losos_at_…`. nginx lets a
//! Bearer header past its Authelia check (`modules/identity.nix`), so the
//! token reaches lososd, which asks LosOS Login about it here: token
//! introspection (RFC 7662) as the confidential client `lososd`, over
//! loopback. A token counts only when LosOS Login says it is active and was
//! issued to the companion; it then acts as the person who approved it,
//! within what that person lets their AI tools do (`crate::agents::Grants`,
//! checked in `crate::http::reach`).
//!
//! LosOS Login checks that a token is introspected at the address it was
//! issued at, so the question carries the address the request came to.
//! Answers are kept for a minute at most, and never past the token's own
//! expiry, so a busy AI tool does not cost LosOS Login a password hash per
//! call; a token revoked at LosOS Login stops working within that minute.
//!
//! LosOS Desktop's backups sign in the same way as a second public client,
//! [`losos_access::BACKUPS_CLIENT_ID`], whose token reaches one route only
//! ([`losos_access::BACKUPS_ROUTE`]): the grant says which client it was
//! issued to, and the HTTP layer holds each to its own routes.

use std::collections::HashMap;
use std::io::{BufReader, Write};
use std::net::TcpStream;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine;
use losos_access::{BACKUPS_CLIENT_ID, COMPANION_CLIENT_ID, TUI_CLIENT_ID};

/// LosOS Login's own address, under its `/auth` path.
const DEFAULT_LOGIN: &str = "127.0.0.1:9091";
/// The secret lososd introspects with: the credential `oidc-lososd`, which
/// `modules/identity.nix` declares and systemd opens into lososd's own
/// credential directory.
const DEFAULT_SECRET_FILE: &str = "/run/credentials/lososd.service/oidc-lososd";
/// The client id that secret belongs to.
const CLIENT_ID: &str = "lososd";
/// The longest an answer is kept.
const KEEP: Duration = Duration::from_secs(60);
/// The most answers kept at once; past it the cache starts again.
const MAX_KEPT: usize = 256;

/// What LosOS Login said about one token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    /// The sign-in name of the person who approved the client.
    pub person: String,
    /// Which client LosOS Login issued it to.
    pub client: Client,
}

/// The public clients of LosOS Login whose tokens lososd takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Client {
    /// The LosOS companion in someone's AI tools.
    Companion,
    /// LosOS Desktop's backups.
    Backups,
    /// The terminal client (`losos`). It acts as the person, with their role.
    Tui,
}

pub struct Companion {
    login: String,
    /// Read once at start. A new secret restarts lososd
    /// (`losos-identity-setup`), so it is never stale, and no request
    /// handler reads a file for it.
    secret: Option<String>,
    kept: Mutex<HashMap<[u8; 32], (Grant, Instant)>>,
}

impl Default for Companion {
    fn default() -> Self {
        Self::from_env()
    }
}

impl Companion {
    pub(crate) fn from_env() -> Companion {
        let var = |name: &str, default: &str| {
            std::env::var(name)
                .ok()
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| default.to_string())
        };
        Companion {
            login: var("LOSOS_LOGIN_ADDR", DEFAULT_LOGIN),
            secret: std::fs::read_to_string(var("LOSOS_OIDC_SECRET_FILE", DEFAULT_SECRET_FILE))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            kept: Mutex::new(HashMap::new()),
        }
    }

    /// Whether `token` looks like LosOS Login's access token (`losos_at_`, or
    /// Authelia's `authelia_at_` until they expire); nothing else is sent to it.
    pub(crate) fn is_login_token(token: &str) -> bool {
        (token.starts_with("losos_at_") || token.starts_with("authelia_at_"))
            && token.len() <= 512
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
    }

    /// The person `token` acts for, when LosOS Login says it is a live
    /// token of the companion's or the backups' issued at `host`.
    pub fn check(&self, token: &str, host: &str) -> Option<Grant> {
        if !Self::is_login_token(token) || !valid_host(host) {
            return None;
        }
        let key = crate::boxid::sha256(format!("{host}\n{token}").as_bytes());
        let now = Instant::now();
        {
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            match kept.get(&key) {
                Some((grant, until)) if *until > now => return Some(grant.clone()),
                Some(_) => {
                    kept.remove(&key);
                }
                None => {}
            }
        }
        let answer = match self.introspect(token, host) {
            Ok(answer) => answer,
            Err(e) => {
                tracing::warn!(error = %e, "LosOS Login could not be asked about a companion token");
                return None;
            }
        };
        let now_secs = chrono::Utc::now().timestamp();
        let (grant, left) = judge(&answer, now_secs)?;
        let until = now + KEEP.min(Duration::from_secs(left));
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        make_room(&mut kept, now);
        kept.insert(key, (grant.clone(), until));
        Some(grant)
    }

    /// One introspection request to LosOS Login, as `lososd`.
    fn introspect(&self, token: &str, host: &str) -> std::io::Result<serde_json::Value> {
        let secret = self.secret.as_deref().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "lososd has no OIDC client secret",
            )
        })?;
        let basic =
            base64::engine::general_purpose::STANDARD.encode(format!("{CLIENT_ID}:{secret}"));
        // The token is letters, digits and `_-.` (checked above): nothing
        // in it needs escaping in a form body.
        let body = format!("token={token}&token_type_hint=access_token");
        let mut stream = TcpStream::connect(&self.login)?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        let head = format!(
            "POST /auth/api/oidc/introspection HTTP/1.1\r\nHost: {host}\r\n\
             X-Forwarded-Proto: https\r\nX-Forwarded-Host: {host}\r\n\
             Authorization: Basic {basic}\r\n\
             Content-Type: application/x-www-form-urlencoded\r\n\
             Accept: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes())?;
        stream.write_all(body.as_bytes())?;
        stream.flush()?;
        let inner = crate::access::read_response(BufReader::new(stream))?;
        if inner.status != 200 {
            return Err(std::io::Error::other(format!(
                "introspection answered {}",
                inner.status
            )));
        }
        Ok(inner.body)
    }
}

/// The grant in an introspection answer, and how many seconds it has
/// left, when it is an active token of the companion's or the backups'.
pub fn judge(answer: &serde_json::Value, now_secs: i64) -> Option<(Grant, u64)> {
    let field = |name: &str| answer.get(name).and_then(serde_json::Value::as_str);
    if answer.get("active").and_then(serde_json::Value::as_bool) != Some(true) {
        return None;
    }
    let client = match field("client_id")? {
        COMPANION_CLIENT_ID => Client::Companion,
        BACKUPS_CLIENT_ID => Client::Backups,
        TUI_CLIENT_ID => Client::Tui,
        _ => return None,
    };
    let person = field("username")?;
    crate::people::validate_name(person).ok()?;
    let exp = answer.get("exp").and_then(serde_json::Value::as_i64)?;
    let left = u64::try_from(exp - now_secs).ok().filter(|s| *s > 0)?;
    Some((
        Grant {
            person: person.to_string(),
            client,
        },
        left,
    ))
}

/// A host as nginx passes it: a name or an address, with a port perhaps.
/// Anything else is not put in a header.
fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 255
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
}

/// When the kept-grants table is full: first drop what has run out, else
/// make room by giving up the grant that would run out soonest. Never the
/// whole table at once: one flood of sign-ins must not empty it for
/// everyone already on the box.
fn make_room(kept: &mut HashMap<[u8; 32], (Grant, Instant)>, now: Instant) {
    if kept.len() >= MAX_KEPT {
        kept.retain(|_, (_, until)| *until > now);
        if kept.len() >= MAX_KEPT {
            if let Some(soonest) = kept
                .iter()
                .min_by_key(|(_, (_, until)): &(_, &(Grant, Instant))| *until)
                .map(|(k, _)| *k)
            {
                kept.remove(&soonest);
            }
        }
    }
}

#[cfg(test)]
mod tests;
