use super::*;

#[test]
fn a_plain_answer_is_read_by_length() {
    let raw = b"HTTP/1.1 200 OK\r\ncontent-length: 11\r\ncontent-type: application/json\r\n\r\n{\"ok\":true}";
    let got = Inner::read(&raw[..]).unwrap();
    assert_eq!(got.status, 200);
    assert_eq!(got.body, serde_json::json!({"ok": true}));
}

#[test]
fn a_chunked_answer_is_put_back_together() {
    let raw = b"HTTP/1.1 409 Conflict\r\nTransfer-Encoding: chunked\r\n\r\n6\r\n{\"a\":1\r\n1\r\n}\r\n0\r\n\r\n";
    let got = Inner::read(&raw[..]).unwrap();
    assert_eq!(got.status, 409);
    assert_eq!(got.body, serde_json::json!({"a": 1}));
}

#[test]
fn a_body_that_is_not_json_comes_back_as_text() {
    let raw = b"HTTP/1.1 404 Not Found\r\n\r\nnot here";
    let got = Inner::read(&raw[..]).unwrap();
    assert_eq!(got.body, serde_json::json!("not here"));
}

fn ready(tag: &str) -> (Ready, HostKey) {
    let dir = std::env::temp_dir().join(format!("losos-access-box-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let owner = HostKey::generate("Owner").unwrap();
    (
        Ready {
            host: HostKey::generate("LosOS box test").unwrap(),
            ring: Keyring::parse(owner.armored_public()).unwrap(),
            tokens: Tokens::new(dir.join("tokens.json")),
            replay: Replay::default(),
            edge_url: None,
        },
        owner,
    )
}

fn opened(ready: &Ready, owner: &HostKey, token: &str, method: &str, path: &str) -> Opened {
    let req = losos_access::Request::build()
        .v(1)
        .host(ready.host.fingerprint().into())
        .token(token.into())
        .method(method.into())
        .path(path.into())
        .ts(1000)
        .nonce(format!("{:032x}", rand_nonce(path, method)))
        .body(serde_json::Value::Null)
        .done();
    let sealed =
        losos_access::Seal::seal_request(owner, &ready.host.as_seeded().unwrap(), &req).unwrap();
    losos_access::open(
        &ready.host,
        &ready.ring,
        sealed.as_bytes(),
        &ready.replay,
        1000,
    )
    .unwrap()
}

fn rand_nonce(a: &str, b: &str) -> u128 {
    a.bytes()
        .chain(b.bytes())
        .fold(7u128, |h, x| h.wrapping_mul(31).wrapping_add(u128::from(x)))
}

#[test]
fn a_token_never_reaches_the_token_routes() {
    let (ready, owner) = ready("routes");
    let (token, _) = ready
        .tokens
        .create(
            &ready.ring,
            &losos_access::NewToken::build()
                .name("laptop")
                .fingerprint(owner.fingerprint())
                .scope(losos_access::Scope::Full)
                .expires_in_days(None)
                .owner(None)
                .done(),
            1000,
        )
        .unwrap();
    for path in [
        "/api/access/tokens",
        "/api/setup/claim",
        "/api/access",
        "/handbook/",
    ] {
        let o = opened(&ready, &owner, &token, "POST", path);
        assert_eq!(
            authorize(&ready, &o, 1000).unwrap_err(),
            Refusal::Path,
            "{path}"
        );
    }
    let o = opened(&ready, &owner, &token, "POST", "/api/change");
    assert!(authorize(&ready, &o, 1000).is_ok());
}

#[test]
fn a_read_token_cannot_change_anything() {
    let (ready, owner) = ready("read");
    let (token, _) = ready
        .tokens
        .create(
            &ready.ring,
            &losos_access::NewToken::build()
                .name("phone")
                .fingerprint(owner.fingerprint())
                .scope(losos_access::Scope::Read)
                .expires_in_days(None)
                .owner(None)
                .done(),
            1000,
        )
        .unwrap();
    let o = opened(&ready, &owner, &token, "GET", "/api/state");
    assert!(authorize(&ready, &o, 1000).is_ok());
    let o = opened(&ready, &owner, &token, "POST", "/api/apply");
    assert_eq!(authorize(&ready, &o, 1000).unwrap_err(), Refusal::Scope);
}
