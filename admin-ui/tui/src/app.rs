//! The API the LosOS app drives: the same sign-in, certificate pin and
//! token store as `losos login` and `losos call`, without a terminal.
//!
//! `admin-ui/app/src-tauri` wraps each method in one Tauri command, so the
//! app and the terminal client share one sign-in per box: log in with either
//! and both are signed in. Nothing here prompts or prints; every refusal is
//! a [`Problem`] whose message the app shows as it is.
//!
//! A box only. An edge still wants the signed envelope and its GPG key,
//! which stay with the terminal client.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::agents::companion::http_for;
use crate::box_session::{refresh_lock, BoxLink};
use crate::discover::{self, Found};
use crate::envelope::{unreachable, Transport};
use crate::http::{Http, HttpError, Trust};
use crate::keychain::Keychain;
use crate::oidc::{self, DeviceCode, OauthError};
use crate::problem::{Problem, Result};
use crate::tr;
use crate::vault::{normalize_url, HostKind, HostRecord, Vault};

const CLIENT_ID: &str = losos_access::TUI_CLIENT_ID;
const SCOPE: &str = "openid profile offline_access";

/// One host the keychain holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub url: String,
    pub kind: HostKind,
    /// A box with a LosOS Login session the app can call with.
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
}

/// What the person does in their browser to approve the app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignIn {
    pub url: String,
    pub link: String,
    pub user_code: String,
    /// Seconds until the code runs out.
    pub expires_in: u64,
}

/// One answer from the box: the HTTP status and the JSON it sent.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    pub status: u16,
    pub body: Value,
}

struct Pending {
    code: DeviceCode,
    tls_pin: Option<String>,
}

/// The app's handle on the keychain and the boxes in it.
pub struct Client {
    keychain: Arc<dyn Keychain + Send + Sync>,
    env: HashMap<String, String>,
    pending: Mutex<HashMap<String, Pending>>,
}

impl Client {
    pub fn new(keychain: Arc<dyn Keychain + Send + Sync>, env: HashMap<String, String>) -> Client {
        Client {
            keychain,
            env,
            pending: Mutex::new(HashMap::new()),
        }
    }

    /// The desktop's Secret Service, as `losos` itself uses it.
    pub fn real() -> Client {
        let env: HashMap<String, String> = std::env::vars().collect();
        let tool = env
            .get("LOSOS_SECRET_TOOL")
            .cloned()
            .unwrap_or_else(|| "secret-tool".into());
        Client::new(Arc::new(crate::keychain::SecretTool::new(tool)), env)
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
        let pinned = self.vault().get_host(&url)?.and_then(|h| h.tls_pin);
        let changed =
            matches!((&pinned, &certificate), (Some(old), Some(new)) if !same_pin(old, new));
        Ok(Probe {
            url,
            certificate,
            pinned,
            changed,
        })
    }

    /// Start LosOS Login's device code. A self-signed box signs in only
    /// when `accepted` names the certificate it shows; a changed certificate
    /// is refused outright, as `losos login` refuses it.
    pub fn begin_sign_in(&self, raw: &str, accepted: Option<&str>) -> Result<SignIn> {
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
        let http = match &probe.certificate {
            Some(pin) => Http::new(Trust::Pinned(pin.clone())),
            None => Http::new(Trust::Public),
        };
        let code =
            oidc::start(&http, &url, CLIENT_ID, SCOPE).map_err(|e| login_problem(&url, e))?;
        let sign_in = SignIn {
            url: url.clone(),
            link: code.link().to_string(),
            user_code: code.user_code.clone(),
            expires_in: code.expires_in,
        };
        self.pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(
                url,
                Pending {
                    code,
                    tls_pin: probe.certificate,
                },
            );
        Ok(sign_in)
    }

    /// Wait until the person approves the code `begin_sign_in` handed out,
    /// keep the tokens in the keychain and answer the box's `/api/me`.
    /// Blocks; the app runs it off the main thread.
    pub fn finish_sign_in(&self, raw: &str) -> Result<Value> {
        let url = parse(raw)?;
        let pending = self
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&url)
            .ok_or_else(|| Problem::new("losos::login", tr!("tui.app.noSignIn", url = &url)))?;
        let http = http_for(pending.tls_pin.as_deref());
        let granted = oidc::finish(
            &http,
            &url,
            CLIENT_ID,
            &pending.code,
            losos_access::now_secs,
        )
        .map_err(|e| login_problem(&url, e))?;
        self.vault().put_host(&HostRecord {
            url: url.clone(),
            kind: HostKind::Box,
            fingerprint: String::new(),
            public_key: String::new(),
            token: String::new(),
            key_fingerprint: String::new(),
            tls_pin: pending.tls_pin,
            edge_url: None,
            access_token: Some(granted.access_token),
            refresh_token: Some(granted.refresh_token),
            expires_at: Some(granted.expires_at),
        })?;
        self.link(&url)?.get("/api/me")
    }

    fn link(&self, url: &str) -> Result<BoxLink> {
        let host = self
            .vault()
            .get_host(url)?
            .filter(HostRecord::login_session)
            .ok_or_else(|| Problem::new("losos::host", tr!("tui.host.unknown", url = url)))?;
        Ok(BoxLink::new(
            self.keychain.clone(),
            &host.url,
            refresh_lock(&self.env, &host.url),
            losos_access::now_secs,
        ))
    }

    /// One request to a signed-in box, as `losos call` makes it: the token
    /// renewed when it runs out, over the pinned certificate. `path` is the
    /// box's own, `/api/...`; nothing that could name another host.
    pub fn call(&self, raw: &str, method: &str, path: &str, body: Value) -> Result<Answer> {
        let url = parse(raw)?;
        if !safe_path(path) {
            return Err(Problem::new(
                "losos::path",
                tr!("tui.app.badPath", path = path),
            ));
        }
        let method = method.to_ascii_uppercase();
        if !matches!(method.as_str(), "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
            return Err(Problem::new(
                "losos::method",
                tr!("tui.app.badMethod", method = &method),
            ));
        }
        let answer = self.link(&url)?.request(&method, path, body)?;
        Ok(Answer {
            status: answer.status,
            body: answer.body,
        })
    }

    /// Hand both tokens back and forget the box. True when LosOS Login
    /// heard it; false when only this computer forgot.
    pub fn sign_out(&self, raw: &str) -> Result<bool> {
        let url = parse(raw)?;
        let vault = self.vault();
        let Some(host) = vault.get_host(&url)? else {
            return Err(Problem::new(
                "losos::host",
                tr!("tui.host.unknown", url = &url),
            ));
        };
        let told = host.login_session()
            && oidc::revoke(
                &http_for(host.tls_pin.as_deref()),
                &url,
                CLIENT_ID,
                host.access_token.as_deref().unwrap_or(""),
                host.refresh_token.as_deref().unwrap_or(""),
            );
        vault.remove_host(&url)?;
        Ok(told)
    }
}

fn parse(raw: &str) -> Result<String> {
    normalize_url(raw).map_err(|e| Problem::new("losos::url", tr!("tui.app.badUrl", detail = e)))
}

/// A path on the box itself. The URL is `<base><path>`, so anything but a
/// plain absolute path could move the request, token and all, to another
/// host (`@evil.example/` right after the host name) or another one
/// spelled `//evil.example`.
fn safe_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && path
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b'\\' && b != b'#')
}

fn same_pin(a: &str, b: &str) -> bool {
    let clean = |s: &str| {
        s.chars()
            .filter(char::is_ascii_hexdigit)
            .collect::<String>()
            .to_ascii_lowercase()
    };
    let (a, b) = (clean(a), clean(b));
    !a.is_empty() && a == b
}

fn login_problem(url: &str, error: OauthError) -> Problem {
    match error {
        OauthError::Transport(e) => unreachable(url, e),
        OauthError::Denied => Problem::new("losos::login", tr!("tui.agents.loginDenied")),
        OauthError::Expired => Problem::new("losos::login", tr!("tui.agents.loginExpired")),
        OauthError::Refused(status) => Problem::new(
            "losos::login",
            tr!("tui.login.refusedStatus", status = status.to_string()),
        ),
        other => Problem::new(
            "losos::login",
            tr!("tui.app.loginFailed", detail = format!("{other:?}")),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_cannot_leave_the_box() {
        assert!(safe_path("/api/health"));
        assert!(safe_path("/api/apps/install?name=x"));
        assert!(safe_path("/api/mail/to?who=a@b.example"));
        for bad in [
            "api/health",
            "//evil.example/x",
            "@evil.example/x",
            "/a\\b",
            "/a b",
            "/a#b",
            "",
        ] {
            assert!(!safe_path(bad), "{bad}");
        }
    }

    #[test]
    fn pins_compare_without_spacing_or_case() {
        assert!(same_pin("ABCD 0123", "abcd0123"));
        assert!(!same_pin("", ""));
        assert!(!same_pin("abcd", "abce"));
    }
}
