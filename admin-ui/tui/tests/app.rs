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
