//! The certificate check: a box's self-signed certificate is taken at login,
//! pinned with the host, and every later call must see the same one.

use std::sync::Arc;

use crate::common::{mock_tls, owner, Cert, Client};
use losos::http::{Http, HttpError, Trust};
use losos::keychain::MemoryKeychain;
use losos::vault::Vault;
use serde_json::json;

fn plain(cert: &Cert) -> String {
    let server = tiny_http::Server::https("127.0.0.1:0", cert.config()).unwrap();
    let url = format!("https://{}", server.server_addr().to_ip().unwrap());
    std::thread::spawn(move || {
        for request in server.incoming_requests() {
            let _ = request.respond(tiny_http::Response::from_string("{}"));
        }
    });
    url
}

#[test]
fn a_self_signed_certificate_is_taken_only_when_asked_and_then_pinned() {
    let a = Cert::new();
    let b = Cert::new();
    let (url_a, url_b) = (plain(&a), plain(&b));

    // No public authority vouches for it.
    let refused = Http::new(Trust::Public).get(&url_a, "application/json");
    assert!(
        matches!(refused, Err(HttpError::Unreachable(_))),
        "{refused:?}"
    );

    // Login takes it as shown and says which one it took.
    let http = Http::new(Trust::FirstUse);
    assert_eq!(http.get(&url_a, "application/json").unwrap().status(), 200);
    assert_eq!(http.taken_certificate(), Some(a.pin()));

    // Every call after it must see that one.
    let pinned = Http::new(Trust::Pinned(a.pin()));
    assert_eq!(
        pinned.get(&url_a, "application/json").unwrap().status(),
        200
    );
    let other = Http::new(Trust::Pinned(a.pin())).get(&url_b, "application/json");
    assert_eq!(other.unwrap_err(), HttpError::CertificateChanged);
}

#[test]
fn login_pins_a_box_certificate_and_calls_go_through_it() {
    let me = owner();
    let cert = Cert::new();
    let host = mock_tls(
        false,
        me.key().armored_public(),
        Box::new(|_, _, _| (200, json!({ "mode": "local" }))),
        &cert,
    );
    let keychain = Arc::new(MemoryKeychain::new());
    let client = Client::with(keychain.clone());
    let r = client.run(&["login", host.url(), "--fingerprint", &cert.pin()], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(r.out().contains("TLS"), "{}", r.out());

    let record = Vault::new(keychain).get_host(host.url()).unwrap().unwrap();
    assert_eq!(*record.tls_pin(), Some(cert.pin()));

    let r = client.run(&["call", "GET", "/api/state"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
}

/// A server that takes only the X25519MLKEM768 hybrid: the client gets in,
/// so its handshake is post-quantum. Native only: the browser build keeps
/// ring, which has no ML-KEM.
#[cfg(not(target_arch = "wasm32"))]
fn post_quantum_only(cert: &Cert) -> String {
    use rustls::crypto::aws_lc_rs::{default_provider, kx_group};
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    let provider = rustls::crypto::CryptoProvider {
        kx_groups: vec![kx_group::X25519MLKEM768],
        ..default_provider()
    };
    let key = PrivatePkcs8KeyDer::from(cert.key_der().clone());
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(cert.der().clone())],
            PrivateKeyDer::Pkcs8(key),
        )
        .unwrap();
    let config = Arc::new(config);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("https://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for tcp in listener.incoming() {
            let mut tcp = tcp.unwrap();
            let mut tls = rustls::ServerConnection::new(config.clone()).unwrap();
            let mut stream = rustls::Stream::new(&mut tls, &mut tcp);
            let mut buf = [0u8; 4096];
            let _ = std::io::Read::read(&mut stream, &mut buf);
            let answer = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}";
            let _ = std::io::Write::write_all(&mut stream, answer);
            stream.conn.send_close_notify();
            let _ = std::io::Write::flush(&mut stream);
        }
    });
    url
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_handshake_with_a_box_is_post_quantum() {
    let cert = Cert::new();
    let url = post_quantum_only(&cert);
    let http = Http::new(Trust::Pinned(cert.pin()));
    assert_eq!(http.get(&url, "application/json").unwrap().status(), 200);
}
