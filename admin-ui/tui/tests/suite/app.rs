// Gated: the app API is the desktop client, gated out on wasm32; the
// wasm32 build compiles the rest of the suite (--all-targets) without it.
#![cfg(not(target_arch = "wasm32"))]

//! The API the `LosOS` app drives (`losos::app)`: probe, check, discover and
//! hosts; sign-in is `LosOS` Login in the web view; every refusal a Problem,
//! no prompt.

use std::sync::Arc;

use crate::common::{mock_tls, owner, Cert};
use losos::app::Client;
use losos::keychain::MemoryKeychain;
use losos::vault::{HostKind, HostRecord, Vault};
use serde_json::json;

fn handler() -> Box<crate::common::Handler> {
    Box::new(|method, path, _body| match (method, path) {
        ("GET", "/api/me") => (200, json!({ "name": "matus", "role": "owner" })),
        ("GET", "/api/storage") => (200, json!({ "used": 1 })),
        _ => (404, json!({ "error": "no such route" })),
    })
}

fn client(keychain: Arc<MemoryKeychain>) -> Client {
    Client::new(keychain)
}

#[test]
fn a_self_signed_box_needs_its_certificate_confirmed() {
    let me = owner();
    let cert = Cert::new();
    let host = mock_tls(false, me.key().armored_public(), handler(), &cert);
    let keychain = Arc::new(MemoryKeychain::new());
    let app = client(keychain.clone());

    let probe = app.probe(host.url()).unwrap();
    assert_eq!(probe.certificate().as_deref(), Some(cert.pin().as_str()));

    let e = app.check(host.url(), None).unwrap_err();
    assert_eq!(e.code(), "losos::certificate_unconfirmed");
    let e = app.check(host.url(), Some("00ff")).unwrap_err();
    assert_eq!(e.code(), "losos::certificate_unconfirmed");

    let checked = app
        .check(host.url(), Some(&cert.pin().to_uppercase()))
        .unwrap();
    assert_eq!(checked.certificate().as_deref(), Some(cert.pin().as_str()));

    // A keychain pin that differs from the shown certificate.
    let url = checked.url().clone();
    Vault::new(keychain.clone())
        .put_host(
            &HostRecord::build()
                .url(url.clone())
                .kind(HostKind::Box)
                .fingerprint(String::new())
                .public_key(String::new())
                .token(String::new())
                .key_fingerprint(String::new())
                .tls_pin(Some("0".repeat(64)))
                .edge_url(None)
                .access_token(None)
                .refresh_token(None)
                .expires_at(None)
                .done(),
        )
        .unwrap();
    let e = app.check(&url, None).unwrap_err();
    assert_eq!(e.code(), "losos::certificate_changed");
    assert_eq!(e.status(), 2);
    assert!(e.hint().is_some());
}

#[test]
fn hosts_shows_the_terminals_own_sign_ins() {
    let keychain = Arc::new(MemoryKeychain::new());
    let app = client(keychain.clone());
    Vault::new(keychain)
        .put_host(
            &HostRecord::build()
                .url("https://box.example".into())
                .kind(HostKind::Box)
                .fingerprint(String::new())
                .public_key(String::new())
                .token(String::new())
                .key_fingerprint(String::new())
                .tls_pin(Some("abcd".into()))
                .edge_url(None)
                .access_token(Some("at".into()))
                .refresh_token(Some("rt".into()))
                .expires_at(None)
                .done(),
        )
        .unwrap();

    let hosts = app.hosts().unwrap();
    assert_eq!(hosts.len(), 1);
    assert!(hosts[0].signed_in(), "the terminal client's own sign-ins");
    assert_eq!(*hosts[0].pinned(), Some("abcd".into()));
}

/// One DNS name, uncompressed.
fn name(out: &mut Vec<u8>, dotted: &str) {
    for label in dotted.trim_end_matches('.').split('.') {
        out.push(u8::try_from(label.len()).unwrap());
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
}

fn record(out: &mut Vec<u8>, owner: &str, kind: u16, data: &[u8]) {
    name(out, owner);
    out.extend_from_slice(&kind.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&120u32.to_be_bytes());
    out.extend_from_slice(&u16::try_from(data.len()).unwrap().to_be_bytes());
    out.extend_from_slice(data);
}

/// What a box's responder sends back to `_losos._tcp` (modules/
/// configuration.nix: the host name, port 80, the release in TXT), for
/// each `(host, service)` given.
fn announcement(boxes: &[(&str, &str)]) -> Vec<u8> {
    let mut out = vec![0, 0, 0x84, 0, 0, 0];
    out.extend_from_slice(&u16::try_from(boxes.len() * 4).unwrap().to_be_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    for (host, service) in boxes {
        let instance = format!("{host}.{service}");
        let mut ptr = Vec::new();
        name(&mut ptr, &instance);
        record(&mut out, service, 12, &ptr);
        let mut srv = vec![0, 0, 0, 0, 0, 80];
        name(&mut srv, &format!("{host}.local"));
        record(&mut out, &instance, 33, &srv);
        let mut txt = Vec::new();
        for s in ["txtvers=1", "version=26.12"] {
            txt.push(u8::try_from(s.len()).unwrap());
            txt.extend_from_slice(s.as_bytes());
        }
        record(&mut out, &instance, 16, &txt);
        record(&mut out, &format!("{host}.local"), 1, &[192, 168, 1, 20]);
    }
    out
}

/// A responder on loopback answering the first query it gets with `reply`,
/// and handing back what it was asked.
fn responder(reply: Vec<u8>) -> (std::net::SocketAddr, std::thread::JoinHandle<Vec<u8>>) {
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let at = socket.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        let mut buf = [0u8; 1500];
        let (n, from) = socket.recv_from(&mut buf).unwrap();
        socket.send_to(&reply, from).unwrap();
        buf[..n].to_vec()
    });
    (at, handle)
}

#[test]
fn boxes_on_the_network_are_listed_and_nothing_is_trusted_for_it() {
    let (at, asked) = responder(announcement(&[
        ("mattbox", "_losos._tcp.local"),
        ("officebox", "_losos._tcp.local"),
    ]));
    let keychain = Arc::new(MemoryKeychain::new());
    let app = client(keychain);

    let found = app.discover_at(at, 600).unwrap();
    let query = asked.join().unwrap();
    assert!(
        query.windows(7).any(|w| w == b"\x06_losos"),
        "asks for _losos._tcp"
    );
    let urls: Vec<&str> = found.iter().map(|f| f.url().as_str()).collect();
    assert_eq!(urls, ["https://mattbox.local", "https://officebox.local"]);
    assert_eq!(found[0].version().as_deref(), Some("26.12"));
    assert!(
        app.hosts().unwrap().is_empty(),
        "being found saves and pins nothing; the box still needs probe, its certificate and LosOS Login"
    );
}

#[test]
fn an_edge_or_a_workstation_on_the_network_is_not_a_box() {
    let (at, _asked) = responder(announcement(&[
        ("gateway", "_losos-edge._tcp.local"),
        ("laptop", "_workstation._tcp.local"),
    ]));
    let keychain = Arc::new(MemoryKeychain::new());
    let found = client(keychain).discover_at(at, 300).unwrap();
    assert!(found.is_empty(), "{found:?}");
}
