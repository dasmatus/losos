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
//! expiry; a token revoked at LosOS Login stops working within that minute.
//! The question, the judging and the table are `losos_chat_core::companion`.
//!
//! LosOS Desktop's backups sign in the same way as a second public client,
//! [`losos_access::BACKUPS_CLIENT_ID`], whose token reaches one route only
//! ([`losos_access::BACKUPS_ROUTE`]): the grant says which client it was
//! issued to, and the HTTP layer holds each to its own routes.

mod session;

use std::io::{BufReader, Error, ErrorKind, Write};
use std::net::TcpStream;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use losos_access::{BACKUPS_CLIENT_ID, COMPANION_CLIENT_ID, TUI_CLIENT_ID};
pub use losos_chat_core::companion::{Client, Grant, Introspection};
use losos_chat_core::companion::{ClientIds, KeptGrants};

pub struct Companion {
    /// LosOS Login's own address, under its `/auth` path.
    login: String,
    /// Read once at start. A new secret restarts lososd
    /// (`losos-identity-setup`), so it is never stale, and no request
    /// handler reads a file for it.
    secret: Option<String>,
    kept: Mutex<KeptGrants>,
    /// The clock `kept` is read by starts here.
    started: Instant,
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
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| default.to_string())
        };
        // The secret lososd introspects with: the credential `oidc-lososd`,
        // which `modules/identity.nix` declares and systemd opens into
        // lososd's own credential directory.
        let secret = var(
            "LOSOS_OIDC_SECRET_FILE",
            "/run/credentials/lososd.service/oidc-lososd",
        );
        let secret = std::fs::read_to_string(secret).ok();
        Self::new(
            var("LOSOS_LOGIN_ADDR", "127.0.0.1:9091"),
            secret
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty()),
        )
    }

    fn new(login: String, secret: Option<String>) -> Companion {
        Companion {
            login,
            secret,
            kept: Mutex::default(),
            started: Instant::now(),
        }
    }

    /// The person `token` acts for, when LosOS Login says it is a live
    /// token of the companion's or the backups' issued at `host`.
    pub fn check(&self, token: &str, host: &str) -> Option<Grant> {
        let asked = Introspection::of(token, host)?;
        let key = crate::box_id::BoxId::sha256(asked.key().as_bytes());
        let now = self.started.elapsed();
        if let Some(grant) = self.kept().recall(&key, now) {
            return Some(grant);
        }
        let answer = match self.introspect(&asked) {
            Ok(answer) => answer,
            Err(e) => {
                tracing::warn!(error = %e, "LosOS Login could not be asked about a companion token");
                return None;
            }
        };
        let (grant, left) = Self::judge(&answer, chrono::Utc::now().timestamp())?;
        self.kept().keep(key, grant.clone(), left, now);
        Some(grant)
    }

    /// Who LosOS Login's `answer` names, by this box's own clients and names.
    fn judge(answer: &serde_json::Value, now_secs: i64) -> Option<(Grant, u64)> {
        let clients = ClientIds::build()
            .companion(COMPANION_CLIENT_ID)
            .backups(BACKUPS_CLIENT_ID)
            .tui(TUI_CLIENT_ID)
            .done();
        Grant::judge(answer, now_secs, &clients, &|name| {
            crate::people::validate_name(name).is_ok()
        })
    }

    fn kept(&self) -> MutexGuard<'_, KeptGrants> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One introspection request to LosOS Login, as `lososd`.
    fn introspect(&self, asked: &Introspection<'_>) -> std::io::Result<serde_json::Value> {
        let secret = self
            .secret
            .as_deref()
            .ok_or_else(|| Error::new(ErrorKind::NotFound, "lososd has no OIDC client secret"))?;
        let mut stream = TcpStream::connect(&self.login)?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        stream.set_write_timeout(Some(Duration::from_secs(10)))?;
        stream.write_all(asked.request(secret).as_bytes())?;
        stream.flush()?;
        let inner = crate::access::Inner::read(BufReader::new(stream))?;
        if inner.status() != 200 {
            return Err(Error::other(format!(
                "introspection answered {}",
                inner.status()
            )));
        }
        Ok(inner.into_body())
    }
}

#[cfg(test)]
mod tests;
