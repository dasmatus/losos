use super::*;

#[test]
fn a_call_round_trips_both_ways() {
    let n1 = fresh_nonce();
    let w = world();
    let server = w.host.as_seeded().unwrap();
    let sealed = Seal::seal_request(&w.owner, &server, &request(&w, 1000, &n1)).unwrap();
    let opened = open(
        &w.host,
        &w.ring,
        sealed.as_bytes(),
        &Replay::default(),
        1000,
    )
    .unwrap();
    assert_eq!(*opened.signer.fingerprint(), w.owner.fingerprint());
    assert_eq!(opened.request.path, "/api/state");

    let answer = Seal::seal(
        &w.host,
        &opened.signer,
        &n1,
        200,
        serde_json::json!({"ok": true}),
    )
    .unwrap();
    let back = open_answer(&w.owner, &server, answer.as_bytes()).unwrap();
    assert_eq!(back.nonce, n1);
    assert_eq!(back.status, 200);
    assert_eq!(back.body, serde_json::json!({"ok": true}));
}

#[test]
fn a_key_that_was_not_seeded_is_refused() {
    let n1 = fresh_nonce();
    let w = world();
    let server = w.host.as_seeded().unwrap();
    let sealed = Seal::seal_request(&w.stranger, &server, &request(&w, 1000, &n1)).unwrap();
    let got = open(
        &w.host,
        &w.ring,
        sealed.as_bytes(),
        &Replay::default(),
        1000,
    );
    assert_eq!(got.unwrap_err(), Refusal::Unsigned);
}

#[test]
fn a_message_for_another_server_is_refused() {
    let n1 = fresh_nonce();
    let w = world();
    let other = HostKey::generate("other box").unwrap().as_seeded().unwrap();
    let sealed = Seal::seal_request(&w.owner, &other, &request(&w, 1000, &n1)).unwrap();
    let got = open(
        &w.host,
        &w.ring,
        sealed.as_bytes(),
        &Replay::default(),
        1000,
    );
    assert_eq!(got.unwrap_err(), Refusal::NotForThisHost);
    assert_eq!(
        open(&w.host, &w.ring, b"not armour", &Replay::default(), 1000).unwrap_err(),
        Refusal::NotForThisHost
    );
}

#[test]
fn a_request_naming_another_host_fingerprint_is_refused() {
    let n1 = fresh_nonce();
    let w = world();
    let server = w.host.as_seeded().unwrap();
    let mut req = request(&w, 1000, &n1);
    req.host = w.stranger.fingerprint().to_string();
    let sealed = Seal::seal_request(&w.owner, &server, &req).unwrap();
    let got = open(
        &w.host,
        &w.ring,
        sealed.as_bytes(),
        &Replay::default(),
        1000,
    );
    assert_eq!(got.unwrap_err(), Refusal::WrongHost);
}

#[test]
fn stale_and_replayed_requests_are_refused() {
    let n1 = fresh_nonce();
    let n2 = fresh_nonce();
    let w = world();
    let server = w.host.as_seeded().unwrap();
    let replay = Replay::default();
    let sealed = Seal::seal_request(&w.owner, &server, &request(&w, 1000, &n1)).unwrap();
    assert_eq!(
        open(
            &w.host,
            &w.ring,
            sealed.as_bytes(),
            &replay,
            1000 + MAX_SKEW_SECS + 1
        )
        .unwrap_err(),
        Refusal::Stale
    );
    assert!(open(&w.host, &w.ring, sealed.as_bytes(), &replay, 1000).is_ok());
    assert_eq!(
        open(&w.host, &w.ring, sealed.as_bytes(), &replay, 1001).unwrap_err(),
        Refusal::Replayed
    );
    // Another nonce is another request.
    let fresh = Seal::seal_request(&w.owner, &server, &request(&w, 1000, &n2)).unwrap();
    assert!(open(&w.host, &w.ring, fresh.as_bytes(), &replay, 1001).is_ok());
}

#[test]
fn an_answer_signed_by_another_key_is_refused() {
    let n1 = fresh_nonce();
    let w = world();
    let owner = w.ring.get(w.owner.fingerprint()).unwrap().clone();
    let forged = Seal::seal(&w.stranger, &owner, &n1, 200, serde_json::Value::Null).unwrap();
    let server = w.host.as_seeded().unwrap();
    assert!(open_answer(&w.owner, &server, forged.as_bytes()).is_err());
}

#[test]
fn a_bad_nonce_is_malformed() {
    let w = world();
    let server = w.host.as_seeded().unwrap();
    let sealed =
        Seal::seal_request(&w.owner, &server, &request(&w, 1000, &fresh_nonce()[..5])).unwrap();
    let got = open(
        &w.host,
        &w.ring,
        sealed.as_bytes(),
        &Replay::default(),
        1000,
    );
    assert!(matches!(got.unwrap_err(), Refusal::Malformed(_)));
}
