// Gated: the app API is the desktop client, gated out on wasm32; the
// wasm32 build compiles the rest of the suite (--all-targets) without it.
#![cfg(not(target_arch = "wasm32"))]

//! The API the LosOS app drives (losos::app): the same LosOS Login, pin
//! and keychain as `losos login`, with every refusal a Problem and no
//! prompt.

mod common;

use std::collections::HashMap;
use std::sync::Arc;

use common::{mock, mock_tls, owner, Cert};
use losos::app::Client;
use losos::keychain::MemoryKeychain;
use losos::vault::Vault;
use serde_json::json;

fn handler() -> Box<common::Handler> {
    Box::new(|method, path, _body| match (method, path) {
        ("GET", "/api/me") => (200, json!({ "name": "matus", "role": "owner" })),
        ("GET", "/api/storage") => (200, json!({ "used": 1 })),
        _ => (404, json!({ "error": "no such route" })),
    })
}

fn client(keychain: Arc<MemoryKeychain>, data: &tempfile::TempDir) -> Client {
    let env = HashMap::from([(
        "XDG_DATA_HOME".to_string(),
        data.path().display().to_string(),
    )]);
    Client::new(keychain, env)
}

#[test]
fn signs_in_calls_and_signs_out_with_the_terminals_store() {
    let me = owner();
    let host = mock(false, me.key.armored_public(), handler());
    let keychain = Arc::new(MemoryKeychain::new());
    let data = tempfile::tempdir().unwrap();
    let app = client(keychain.clone(), &data);

    let probe = app.probe(&host.url).unwrap();
    assert_eq!(probe.certificate, None, "plain http shows no certificate");
    assert!(!probe.changed);

    let sign_in = app.begin_sign_in(&host.url, None).unwrap();
    assert_eq!(sign_in.user_code, "WDJBMJHT");
    let me_doc = app.finish_sign_in(&host.url).unwrap();
    assert_eq!(me_doc["name"], "matus");

    let hosts = app.hosts().unwrap();
    assert_eq!(hosts.len(), 1);
    assert!(hosts[0].signed_in);
    // The terminal client reads the very same record.
    assert!(Vault::new(keychain.clone())
        .get_host(&host.url)
        .unwrap()
        .unwrap()
        .login_session());

    let answer = app
        .call(&host.url, "get", "/api/storage", json!(null))
        .unwrap();
    assert_eq!(answer.status, 200);
    assert_eq!(answer.body["used"], 1);

    assert!(app.sign_out(&host.url).unwrap(), "LosOS Login heard it");
    assert!(!host.login.lock().unwrap().revoked.is_empty());
    assert!(app.hosts().unwrap().is_empty());
    assert!(app
        .call(&host.url, "GET", "/api/storage", json!(null))
        .is_err());
}

#[test]
fn a_path_that_could_leave_the_box_is_refused_before_any_request() {
    let me = owner();
    let host = mock(false, me.key.armored_public(), handler());
    let keychain = Arc::new(MemoryKeychain::new());
    let data = tempfile::tempdir().unwrap();
    let app = client(keychain, &data);
    app.begin_sign_in(&host.url, None).unwrap();
    app.finish_sign_in(&host.url).unwrap();
    let before = host.calls.lock().unwrap().len();
    for path in ["@evil.example/api", "//evil.example/api", "api/me", "/a b"] {
        let e = app.call(&host.url, "GET", path, json!(null)).unwrap_err();
        assert_eq!(e.code, "losos::path", "{path}");
    }
    assert_eq!(
        app.call(&host.url, "TRACE", "/api/me", json!(null))
            .unwrap_err()
            .code,
        "losos::method"
    );
    assert_eq!(host.calls.lock().unwrap().len(), before);
}

#[test]
fn a_self_signed_box_needs_its_certificate_confirmed_and_is_pinned() {
    let me = owner();
    let cert = Cert::new();
    let host = mock_tls(false, me.key.armored_public(), handler(), &cert);
    let keychain = Arc::new(MemoryKeychain::new());
    let data = tempfile::tempdir().unwrap();
    let app = client(keychain.clone(), &data);

    let probe = app.probe(&host.url).unwrap();
    assert_eq!(probe.certificate.as_deref(), Some(cert.pin().as_str()));

    let e = app.begin_sign_in(&host.url, None).unwrap_err();
    assert_eq!(e.code, "losos::certificate_unconfirmed");
    let e = app.begin_sign_in(&host.url, Some("00ff")).unwrap_err();
    assert_eq!(e.code, "losos::certificate_unconfirmed");

    app.begin_sign_in(&host.url, Some(&cert.pin().to_uppercase()))
        .unwrap();
    app.finish_sign_in(&host.url).unwrap();
    let record = Vault::new(keychain).get_host(&host.url).unwrap().unwrap();
    assert_eq!(record.tls_pin, Some(cert.pin()));
    assert_eq!(app.hosts().unwrap()[0].pinned, Some(cert.pin()));
}

#[test]
fn finishing_without_a_started_sign_in_is_refused() {
    let keychain = Arc::new(MemoryKeychain::new());
    let data = tempfile::tempdir().unwrap();
    let app = client(keychain, &data);
    let e = app.finish_sign_in("https://box.example").unwrap_err();
    assert_eq!(e.code, "losos::login");
}

/// One DNS name, uncompressed.
fn name(out: &mut Vec<u8>, dotted: &str) {
    for label in dotted.trim_end_matches('.').split('.') {
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
}

fn record(out: &mut Vec<u8>, owner: &str, kind: u16, data: &[u8]) {
    name(out, owner);
    out.extend_from_slice(&kind.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&120u32.to_be_bytes());
    out.extend_from_slice(&(data.len() as u16).to_be_bytes());
    out.extend_from_slice(data);
}

/// What a box's responder sends back to `_losos._tcp` (modules/
/// configuration.nix: the host name, port 80, the release in TXT), for
/// each `(host, service)` given.
fn announcement(boxes: &[(&str, &str)]) -> Vec<u8> {
    let mut out = vec![0, 0, 0x84, 0, 0, 0];
    out.extend_from_slice(&((boxes.len() * 4) as u16).to_be_bytes());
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
            txt.push(s.len() as u8);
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
    let data = tempfile::tempdir().unwrap();
    let app = client(keychain, &data);

    let found = app.discover_at(at, 600).unwrap();
    let query = asked.join().unwrap();
    assert!(
        query.windows(7).any(|w| w == b"\x06_losos"),
        "asks for _losos._tcp"
    );
    let urls: Vec<&str> = found.iter().map(|f| f.url.as_str()).collect();
    assert_eq!(urls, ["https://mattbox.local", "https://officebox.local"]);
    assert_eq!(found[0].version.as_deref(), Some("26.12"));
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
    let data = tempfile::tempdir().unwrap();
    let found = client(keychain, &data).discover_at(at, 300).unwrap();
    assert!(found.is_empty(), "{found:?}");
}
