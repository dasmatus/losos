//! People from other boxes, known by their chat address.
//!
//! A person on another box (`@eva:kitchenbox.local`) has no account here
//! and no password to give. Their own box vouches for them the way Matrix
//! vouches for a person to any service: it hands them an OpenID token
//! (lososd's `POST /api/chat/openid`), they bring it here, and this box asks
//! their homeserver whose token it is, at
//! `https://<server>/_matrix/federation/v1/openid/userinfo`. The answer
//! names the person, and only a person of that same server: a server
//! cannot vouch for someone on another.
//!
//! The person then gets an account of their own here ([`Store::ensure_remote_user`]),
//! whose login is their address without the `@` and which no person of
//! this box can have, and a token for this browser. What they may do is
//! [`super::auth`]'s: read and take part in public repositories and in the
//! ones whose owner made them a collaborator, never the box's internal ones.
//!
//! Boxes on a LAN answer with certificates they made themselves. With
//! `self_signed` the certificate is not checked against an authority;
//! instead the key in it is kept the first time a server answers
//! (`matrix_servers`), and a different key later is refused, the way the
//! cloud's mesh links keep a box's key.
//!
//! [`Store::ensure_remote_user`]: super::db::Store::ensure_remote_user

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::access::{Hex, Scopes};
use losos_forge_core::matrix::{
    AskError, Certificate, Exchange, Federation, NewSession, ServerName,
};
use rusqlite::{params, OptionalExtension};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName as TlsName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use serde_json::{json, Value};

use super::db::Store;
use super::server::{self, Fail, State};

type Answer = Result<HttpResponse, Fail>;

/// How long one question to another server may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// How this box reaches other homeservers.
#[derive(Debug, Clone, Default)]
pub struct MatrixConfig {
    /// Take a certificate nothing vouches for, and keep its key.
    pub self_signed: bool,
    /// Where to reach a server instead of finding it (`name` to a base URL
    /// such as `http://127.0.0.1:8448`), for tests.
    pub urls: HashMap<String, String>,
    /// This box's own chat server name: its people sign in with LosOS
    /// Login, never through it.
    pub own: Option<String>,
}

/// Ask `server` whose OpenID token `token` is, and return the user ID,
/// which is always on `server`. `Ok(None)`: the server does not know the
/// token (expired, made up, or for another server).
pub(crate) fn whose_token(
    store: &Store,
    config: &MatrixConfig,
    server: &str,
    token: &str,
) -> Result<Option<String>, AskError> {
    let base = base_url(store, config, server);
    let (status, body) = get(store, config, server, &Federation::whose(&base, token))?;
    Federation::vouched(server, status, &body)
}

/// Where a server's federation API is: a test's address, the server name
/// itself when it carries a port, what `/.well-known/matrix/server` says,
/// or port 8448.
fn base_url(store: &Store, config: &MatrixConfig, server: &str) -> String {
    if let Some(url) = config.urls.get(server) {
        return url.trim_end_matches('/').to_string();
    }
    if let Some(url) = Federation::named(server) {
        return url;
    }
    let known = get(store, config, server, &Federation::well_known(server));
    Federation::found(server, known.ok().as_ref())
}

/// One `GET`, answered as JSON. `server` names whose key a self-signed
/// certificate is kept under.
fn get(
    store: &Store,
    config: &MatrixConfig,
    server: &str,
    url: &str,
) -> Result<(u16, Value), AskError> {
    let unreachable = || AskError::Unreachable(server.to_string());
    let to = Exchange::parse(url).ok_or_else(unreachable)?;
    let addr = (to.host, to.port)
        .to_socket_addrs()
        .map_err(|_| unreachable())?
        .next()
        .ok_or_else(unreachable)?;
    // Another server's name never leads back into this box.
    if !config.urls.contains_key(server) && !ServerName::may_be_at(addr.ip()) {
        return Err(unreachable());
    }
    let tcp = TcpStream::connect_timeout(&addr, TIMEOUT).map_err(|_| unreachable())?;
    tcp.set_read_timeout(Some(TIMEOUT))
        .map_err(|_| unreachable())?;
    tcp.set_write_timeout(Some(TIMEOUT))
        .map_err(|_| unreachable())?;
    let request = to.request();
    let mut raw = Vec::new();
    if to.tls {
        let seen = Arc::new(Mutex::new(None));
        let tls_config =
            client_config(config.self_signed, seen.clone()).map_err(|_| unreachable())?;
        let name = TlsName::try_from(to.host.to_string()).map_err(|_| unreachable())?;
        let conn =
            rustls::ClientConnection::new(Arc::new(tls_config), name).map_err(|_| unreachable())?;
        let mut stream = rustls::StreamOwned::new(conn, tcp);
        stream
            .write_all(request.as_bytes())
            .map_err(|_| unreachable())?;
        if config.self_signed {
            let key = seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
                .ok_or_else(unreachable)?;
            keep_key(store, server, &key)?;
        }
        read_all(&mut stream, &mut raw);
    } else {
        let mut tcp = tcp;
        tcp.write_all(request.as_bytes())
            .map_err(|_| unreachable())?;
        read_all(&mut tcp, &mut raw);
    }
    Exchange::answer(&raw).ok_or_else(|| AskError::Garbled(server.into()))
}

/// Read until the other end closes, or the answer is too long, or a read
/// fails (a TLS close without notify included): what came is the answer.
fn read_all(r: &mut impl Read, out: &mut Vec<u8>) {
    let mut buf = [0u8; 8192];
    while out.len() < Exchange::most_read() {
        match r.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => out.extend_from_slice(&buf[..n]),
        }
    }
}

/// The first key a server answered with is kept; another one later is
/// refused.
fn keep_key(store: &Store, server: &str, key: &str) -> Result<(), AskError> {
    let name = server.to_ascii_lowercase();
    let conn = store.conn();
    let known: Option<String> = conn
        .query_row(
            "SELECT key FROM matrix_servers WHERE name = ?1",
            [&name],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| AskError::Unreachable(server.into()))?;
    match known {
        Some(k) if k == key => Ok(()),
        Some(_) => Err(AskError::KeyChanged(server.into())),
        None => {
            conn.execute(
                "INSERT INTO matrix_servers (name, key, seen) VALUES (?1, ?2, ?3)",
                params![name, key, super::now()],
            )
            .map_err(|_| AskError::Unreachable(server.into()))?;
            Ok(())
        }
    }
}

fn client_config(
    self_signed: bool,
    seen: Arc<Mutex<Option<String>>>,
) -> Result<ClientConfig, rustls::Error> {
    // aws-lc-rs puts the X25519MLKEM768 hybrid first in its default key
    // exchanges, so this TLS connection is post-quantum where the peer is.
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let builder = ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()?;
    if self_signed {
        return Ok(builder
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(KeepKey { provider, seen }))
            .with_no_client_auth());
    }
    let mut roots = rustls::RootCertStore::empty();
    for cert in rustls_native_certs::load_native_certs().certs {
        let _ = roots.add(cert);
    }
    Ok(builder.with_root_certificates(roots).with_no_client_auth())
}

/// Takes any certificate, notes the SHA-256 of the public key in it, and
/// still checks that the server holds that key.
#[derive(Debug)]
struct KeepKey {
    provider: Arc<rustls::crypto::CryptoProvider>,
    seen: Arc<Mutex<Option<String>>>,
}

impl ServerCertVerifier for KeepKey {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &TlsName<'_>,
        _ocsp: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let spki = Certificate::public_key_info(end_entity.as_ref()).ok_or(
            rustls::Error::InvalidCertificate(rustls::CertificateError::BadEncoding),
        )?;
        let digest = ring::digest::digest(&ring::digest::SHA256, spki);
        *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = Some(Hex::of(digest.as_ref()));
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

// ── The routes ──────────────────────────────────────────────────────────────

pub fn routes(scope: actix_web::Scope) -> actix_web::Scope {
    scope.route("/matrix/session", web::post().to(session))
}

/// `POST /api/v1/matrix/session`: a person from another box signs in with
/// the OpenID token their box gave them, and gets a token for this
/// browser.
async fn session(req: HttpRequest, body: web::Json<NewSession>, state: web::Data<State>) -> Answer {
    // A person of this box is signed in already; this is for the others.
    let c = server::caller(&req, &state)?;
    if c.user().is_some_and(|u| !u.is_remote()) {
        return Err(Fail::bad("You are signed in to this box already."));
    }
    let server = body.server(state.config.matrix.own.as_deref())?;
    let display = body.shown_name();
    let token = body.access_token.clone();
    let state2 = state.clone();
    let server2 = server.clone();
    let asked =
        web::block(move || whose_token(&state2.store, &state2.config.matrix, &server2, &token))
            .await
            .map_err(|_| {
                Fail::new(
                    actix_web::http::StatusCode::BAD_GATEWAY,
                    "The check stopped.",
                )
            })?;
    let id = match asked {
        Ok(Some(id)) => id,
        Ok(None) => return Err(NewSession::not_vouched(&server).into()),
        Err(e) => {
            return Err(Fail::new(
                actix_web::http::StatusCode::BAD_GATEWAY,
                e.to_string(),
            ))
        }
    };
    let user = state.store.ensure_remote_user(&id, &display)?;
    let name = format!("Signed in from {server} {}", super::now());
    let (_, value) = state
        .store
        .create_token(user.id, &name, &Scopes::of_a_guest())?;
    tracing::info!(person = %id, "a person from another box signed in");
    Ok(HttpResponse::Created().json(json!({
        "token": value,
        "login": user.login,
        "matrix_id": id,
        "full_name": user.full_name,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_keeps_the_key_it_first_answered_with() {
        let store = Store::in_memory().unwrap();
        keep_key(&store, "kitchenbox.local", "k1").unwrap();
        keep_key(&store, "KITCHENBOX.local", "k1").unwrap();
        assert!(matches!(
            keep_key(&store, "kitchenbox.local", "k2"),
            Err(AskError::KeyChanged(_))
        ));
    }
}
