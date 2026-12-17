use super::*;

#[test]
fn an_honest_hello_is_introduced() {
    let intro = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge_key(), ours()),
        &anchors(),
        1_800_000_000,
    )
    .unwrap();
    assert_eq!(intro.owner.user_id, "Ada Gateway <ada@example.net>");
    assert_eq!(intro.ek_id.len(), 68);
    let (_, req) = challenge(&intro, test_nonce(), &mut rand::thread_rng()).unwrap();
    assert!(tpm::parse_credential_file(&hex::decode(req.credential).unwrap()).is_ok());
}

#[test]
fn changed_payouts_another_url_a_foreign_nonce_and_an_unknown_maker_are_refused() {
    let edge = edge_key();
    let mut changed = ours();
    changed.insert("base".into(), base_address().into());
    let r = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge, changed),
        &anchors(),
        1_800_000_000,
    )
    .unwrap_err();
    assert_eq!(r.code(), "payoutChanged");
    assert!(!r.tampered());

    let r = introduce(
        "http://other:8080",
        test_nonce(),
        &hello(&edge, ours()),
        &anchors(),
        1_800_000_000,
    )
    .unwrap_err();
    assert_eq!(r.code(), "wrongUrl");

    let r = introduce(
        gateway_url(),
        "ffff",
        &hello(&edge, ours()),
        &anchors(),
        1_800_000_000,
    )
    .unwrap_err();
    assert_eq!(r, Refusal::NonceSignature);

    let mut no_roots = anchors();
    no_roots.tpm_roots.clear();
    let r = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge, ours()),
        &no_roots,
        1_800_000_000,
    )
    .unwrap_err();
    assert_eq!(r.code(), "unknownTpm");

    let mut none = anchors();
    none.payouts.clear();
    let r = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge, BTreeMap::new()),
        &none,
        1_800_000_000,
    )
    .unwrap_err();
    assert_eq!(r, Refusal::NoPayouts);
}

#[test]
fn the_tls_key_is_signed_and_another_in_its_place_is_refused() {
    let edge = edge_key();
    let intro = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge, ours()),
        &anchors(),
        1_800_000_000,
    )
    .unwrap();
    assert_eq!(intro.tls_key, tls_key());

    // A machine in between that ends TLS itself names its own key.
    let mut swapped = hello(&edge, ours());
    swapped.tls_key = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".into();
    let r = introduce(
        gateway_url(),
        test_nonce(),
        &swapped,
        &anchors(),
        1_800_000_000,
    )
    .unwrap_err();
    assert_eq!(r, Refusal::NonceSignature);

    let mut garbled = hello(&edge, ours());
    garbled.tls_key = "not a pin".into();
    let r = introduce(
        gateway_url(),
        test_nonce(),
        &garbled,
        &anchors(),
        1_800_000_000,
    )
    .unwrap_err();
    assert_eq!(r.code(), "malformed");
}
