//! The API the LosOS app drives: find boxes, check a box's certificate
//! before its web view opens, list what the keychain holds.
//!
//! - [`Client::probe`]: reach a box anonymously, learn its certificate.
//! - [`Client::check`]: probe plus the certificate guard; a confirmed
//!   certificate is the caller's to remember.
//! - [`Client::discover`], [`Client::discover_at`]: boxes announcing
//!   `_losos._tcp`, not in the keychain yet.
//! - [`Client::hosts`]: every host the keychain holds.
//!
//! Sign-in is LosOS Login in the web view; the app keeps no tokens. Nothing
//! here prompts or prints; every refusal is a [`Problem`] whose message the
//! app shows as it is.
//!
//! A box only. An edge still wants the signed envelope and its GPG key,
//! which stay with the terminal client.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;

use crate::discover::{self, Found};
use crate::envelope::unreachable;
use crate::http::{Http, HttpError, Trust};
use crate::keychain::Keychain;
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::{normalize_url, HostKind, Vault};

/// One host the keychain holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub url: String,
    pub kind: HostKind,
    /// A box with a LosOS Login session in the keychain, from this app or
    /// the terminal client.
    pub signed_in: bool,
    /// The pinned certificate's SHA-256, hex, for a self-signed box.
    pub pinned: Option<String>,
}

/// What a box showed before any sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    /// The address as the keychain spells it.
    pub url: String,
    /// The certificate's SHA-256, hex, when no public authority vouches
    /// for it. The person confirms this one before signing in.
    pub certificate: Option<String>,
    /// The certificate pinned at an earlier sign-in, if any.
    pub pinned: Option<String>,
    /// The box shows another certificate than the pinned one.
    pub changed: bool,
    #[serde(skip)]
    pub certificate_der: Option<Vec<u8>>,
}

/// The app's handle on the keychain and the boxes in it.
pub struct Client {
    keychain: Arc<dyn Keychain + Send + Sync>,
}

impl Client {
    pub fn new(keychain: Arc<dyn Keychain + Send + Sync>) -> Client {
        Client { keychain }
    }

    /// The desktop's Secret Service, as `losos` itself uses it.
    pub fn real() -> Client {
        let tool = std::env::var("LOSOS_SECRET_TOOL").unwrap_or_else(|_| "secret-tool".into());
        Client::new(Arc::new(crate::keychain::SecretTool::new(tool)))
    }

    fn vault(&self) -> Vault {
        Vault::new(self.keychain.clone())
    }

    /// Boxes announcing `_losos._tcp` on this network that the keychain
    /// does not hold yet, found by mDNS for `window_ms` (half a second to
    /// five). Nothing about a box is trusted for being found: the app
    /// still probes it, shows a self-signed certificate for confirming and
    /// signs in with LosOS Login, exactly as for a typed address. Works the
    /// same with or without an edge, since the box announces itself.
    pub fn discover(&self, window_ms: u64) -> Result<Vec<Found>> {
        let window = Duration::from_millis(window_ms.clamp(500, 5_000));
        self.unsaved(discover::browse(window))
    }

    /// [`Client::discover`] asking `target` instead of the mDNS group, for
    /// tests and for a network whose responder sits on one address.
    pub fn discover_at(&self, target: SocketAddr, window_ms: u64) -> Result<Vec<Found>> {
        let window = Duration::from_millis(window_ms.clamp(50, 5_000));
        let found = discover::browse_at(target, window).unwrap_or_default();
        self.unsaved(found)
    }

    fn unsaved(&self, found: Vec<Found>) -> Result<Vec<Found>> {
        let saved: Vec<String> = self
            .vault()
            .list_hosts()?
            .into_iter()
            .map(|h| h.url)
            .collect();
        Ok(found
            .into_iter()
            .filter(|f| {
                normalize_url(&f.url)
                    .map(|u| !saved.contains(&u))
                    .unwrap_or(false)
            })
            .collect())
    }

    /// Every host the keychain holds, boxes and edges alike.
    pub fn hosts(&self) -> Result<Vec<Host>> {
        Ok(self
            .vault()
            .list_hosts()?
            .into_iter()
            .map(|h| Host {
                signed_in: h.login_session(),
                url: h.url,
                kind: h.kind,
                pinned: h.tls_pin,
            })
            .collect())
    }

    /// Reach the box anonymously and learn its certificate. Sends no token.
    pub fn probe(&self, raw: &str) -> Result<Probe> {
        let url = parse(raw)?;
        let http = Http::new(Trust::FirstUse);
        http.get(&format!("{url}/api/health"), "application/json")
            .map_err(|e| match e {
                HttpError::Unreachable(detail) | HttpError::NoConnection(detail) => Problem::new(
                    "losos::unreachable",
                    tr!("tui.login.unreachable", url = &url, detail = detail),
                ),
                other => unreachable(&url, other),
            })?;
        let certificate = http.taken_certificate();
        let certificate_der = if certificate.is_some() {
            http.taken_certificate_der()
        } else {
            None
        };
        let pinned = self.vault().get_host(&url)?.and_then(|h| h.tls_pin);
        let changed =
            matches!((&pinned, &certificate), (Some(old), Some(new)) if !same_pin(old, new));
        Ok(Probe {
            url,
            certificate,
            pinned,
            changed,
            certificate_der,
        })
    }

    /// The guard the app runs before it opens a box's web UI; a confirmed
    /// certificate is the caller's to remember.
    pub fn check(&self, raw: &str, accepted: Option<&str>) -> Result<Probe> {
        let probe = self.probe(raw)?;
        let url = probe.url.clone();
        if probe.changed {
            return Err(Problem::new(
                "losos::certificate_changed",
                tr!("tui.login.certChanged2", url = &url),
            )
            .help(tr!("tui.login.changed4", url = &url))
            .exit(2));
        }
        if let Some(pin) = probe.certificate.as_deref() {
            let pinned = probe
                .pinned
                .as_deref()
                .is_some_and(|old| same_pin(old, pin));
            let confirmed = accepted.is_some_and(|said| same_pin(said, pin));
            if !pinned && !confirmed {
                return Err(Problem::new(
                    "losos::certificate_unconfirmed",
                    tr!("tui.app.confirmCertificate", url = &url),
                )
                .exit(2));
            }
        }
        Ok(probe)
    }
}

fn parse(raw: &str) -> Result<String> {
    normalize_url(raw).map_err(|e| Problem::new("losos::url", tr!("tui.app.badUrl", detail = e)))
}

/// Two spellings of one certificate SHA-256: spacing, colons and case aside.
pub fn same_pin(a: &str, b: &str) -> bool {
    let clean = |s: &str| {
        s.chars()
            .filter(char::is_ascii_hexdigit)
            .collect::<String>()
            .to_ascii_lowercase()
    };
    let (a, b) = (clean(a), clean(b));
    !a.is_empty() && a == b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_compare_without_spacing_or_case() {
        assert!(same_pin("ABCD 0123", "abcd0123"));
        assert!(!same_pin("", ""));
        assert!(!same_pin("abcd", "abce"));
    }
}
