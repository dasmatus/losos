//! HTTP and HTTPS for the two kinds of request this client makes: the host
//! key at login, and the envelope after it.
//!
//! The certificate check is ours. A certificate a public authority vouches
//! for passes as anywhere. A box serves its own self-signed one
//! (`modules/tls.nix`), which no authority knows, so the client pins it the
//! way it pins the host key: at login the certificate is taken as shown and
//! its SHA-256 kept with the host, and every later call must see that same
//! certificate. Login can take any certificate because trust there comes
//! from the host key's fingerprint, which the owner compares by eye, and
//! every call after it is sealed to that key whatever carries it.

use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rustls::client::WebPkiServerVerifier;
use rustls::crypto::CryptoProvider;
use rustls::RootCertStore;

mod verifier;
use verifier::Verifier;

/// Which certificates a connection accepts beyond the ones the web trusts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trust {
    /// Only a certificate a public authority vouches for.
    Public,
    /// That, or exactly this certificate (SHA-256, hex).
    Pinned(String),
    /// Any certificate; the one shown is recorded. Login only.
    FirstUse,
}

#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub content_type: String,
    /// `WWW-Authenticate`, when the answer asks for credentials.
    pub authenticate: Option<String>,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    /// No answer: a timeout, a certificate nobody vouches for, a broken
    /// connection.
    Unreachable(String),
    /// No connection at all: the name did not resolve, or nothing took the
    /// connection. Nothing was sent.
    NoConnection(String),
    /// The pinned certificate was replaced.
    CertificateChanged,
}

/// One client per host, with that host's trust.
#[derive(Clone)]
pub struct Http {
    agent: ureq::Agent,
    verifier: Arc<Verifier>,
}

/// The largest answer read: the envelope's own limit is 1 MiB of plaintext,
/// and armour adds a third.
const MAX_BODY: u64 = 4 << 20;

impl Http {
    /// aws-lc-rs, whose default key exchanges put the X25519MLKEM768
    /// hybrid first; ring, which has no ML-KEM, only where aws-lc-rs does
    /// not build (the browser).
    #[cfg(not(target_arch = "wasm32"))]
    fn provider() -> CryptoProvider {
        rustls::crypto::aws_lc_rs::default_provider()
    }

    #[cfg(target_arch = "wasm32")]
    fn provider() -> CryptoProvider {
        rustls::crypto::ring::default_provider()
    }

    /// # Panics
    /// Never: the bundled roots and default versions are valid.
    #[must_use]
    pub fn new(trust: Trust) -> Http {
        let provider = Arc::new(Http::provider());
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let web = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone())
            .build()
            .expect("the bundled roots are valid");
        let verifier = Arc::new(Verifier {
            web,
            provider: provider.clone(),
            trust,
            seen: Mutex::new(None),
            seen_der: Mutex::new(None),
            changed: Mutex::new(false),
        });
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("the provider supports the default versions")
            .dangerous()
            .with_custom_certificate_verifier(verifier.clone())
            .with_no_client_auth();
        let agent = ureq::AgentBuilder::new()
            .tls_config(Arc::new(config))
            .timeout_connect(Duration::from_secs(15))
            .timeout(Duration::from_secs(120))
            .redirects(0)
            .build();
        Http { agent, verifier }
    }

    /// The SHA-256 of a certificate that was taken only because of the
    /// trust this client was made with: what login pins.
    /// # Panics
    /// When the verifier's lock is poisoned.
    #[must_use]
    pub fn taken_certificate(&self) -> Option<String> {
        self.verifier.seen.lock().unwrap().clone()
    }

    /// The certificate itself, DER, when it passed only by the trust this
    /// client was made with (the box's own, pinned at login).
    /// # Panics
    /// When the verifier's lock is poisoned.
    #[must_use]
    pub fn taken_certificate_der(&self) -> Option<Vec<u8>> {
        self.verifier.seen_der.lock().unwrap().clone()
    }

    /// # Errors
    /// When the host cannot be reached or answers an error.
    pub fn get(&self, url: &str, accept: &str) -> Result<Response, HttpError> {
        self.send(self.agent.get(url).set("Accept", accept), None)
    }

    /// A GET with a Bearer token: the companion's calls.
    /// # Errors
    /// When the host cannot be reached or answers an error.
    pub fn get_bearer(&self, url: &str, accept: &str, token: &str) -> Result<Response, HttpError> {
        let request = self
            .agent
            .get(url)
            .set("Accept", accept)
            .set("Authorization", &format!("Bearer {token}"));
        self.send(request, None)
    }

    /// `method` with a Bearer token. `body` is sent when present.
    /// # Errors
    /// When the host cannot be reached or answers an error.
    pub fn exchange(
        &self,
        method: &str,
        url: &str,
        token: &str,
        body: Option<&str>,
    ) -> Result<Response, HttpError> {
        let mut request = self
            .agent
            .request(method, url)
            .set("Accept", "application/json")
            .set("Authorization", &format!("Bearer {token}"));
        if body.is_some() {
            request = request.set("Content-Type", "application/json");
        }
        self.send(request, body)
    }

    /// # Errors
    /// When the host cannot be reached or answers an error.
    pub fn post(
        &self,
        url: &str,
        content_type: &str,
        accept: &str,
        body: &str,
    ) -> Result<Response, HttpError> {
        let request = self
            .agent
            .post(url)
            .set("Content-Type", content_type)
            .set("Accept", accept);
        self.send(request, Some(body))
    }

    fn send(&self, request: ureq::Request, body: Option<&str>) -> Result<Response, HttpError> {
        let url = request.url().to_string();
        let result = match body {
            Some(b) => request.send_string(b),
            None => request.call(),
        };
        let response = match result {
            Ok(r) | Err(ureq::Error::Status(_, r)) => r,
            Err(ureq::Error::Transport(t)) => {
                if *self.verifier.changed.lock().unwrap() {
                    return Err(HttpError::CertificateChanged);
                }
                let mut detail = t.to_string();
                // ureq counts a refused handshake as a failed connection, but
                // the handshake means something answered; only a connection
                // that never opened is safe to try elsewhere.
                let mut handshake = false;
                let mut source = std::error::Error::source(&t);
                while let Some(cause) = source {
                    handshake |= cause.is::<rustls::Error>()
                        || cause
                            .downcast_ref::<std::io::Error>()
                            .and_then(|io| io.get_ref())
                            .is_some_and(
                                <dyn std::error::Error
                                    + std::marker::Send
                                    + std::marker::Sync
                                    + 'static>::is::<rustls::Error>,
                            );
                    let more = cause.to_string();
                    if !detail.contains(&more) {
                        detail = format!("{detail}: {more}");
                    }
                    source = cause.source();
                }
                tracing::debug!(%url, %detail, "no answer");
                return Err(match t.kind() {
                    ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed if !handshake => {
                        HttpError::NoConnection(detail)
                    }
                    _ => HttpError::Unreachable(detail),
                });
            }
        };
        let status = response.status();
        let content_type = response.header("content-type").unwrap_or("").to_string();
        let authenticate = response.header("www-authenticate").map(str::to_string);
        let mut text = String::new();
        response
            .into_reader()
            .take(MAX_BODY)
            .read_to_string(&mut text)
            .map_err(|e| HttpError::Unreachable(e.to_string()))?;
        tracing::debug!(%url, status, %content_type, bytes = text.len(), "answer");
        Ok(Response {
            status,
            content_type,
            authenticate,
            body: text,
        })
    }
}
