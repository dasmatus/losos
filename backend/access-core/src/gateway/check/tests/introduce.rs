use super::*;

#[test]
fn an_honest_hello_is_introduced() {
    let intro = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge_key(), ours()),
        &anchors(),
    )
    .unwrap();
    assert_eq!(*intro.owner().user_id(), "Ada Gateway <ada@example.net>");
    assert_eq!(intro.ek_id().len(), 68);
    let (_, req) = intro.challenge(test_nonce(), &mut rand::rng()).unwrap();
    assert!(Credential::from_file(&hex::decode(req.credential()).unwrap()).is_ok());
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
    )
    .unwrap_err();
    assert_eq!(r.code(), "payoutChanged");
    assert!(!r.tampered());

    let r = introduce(
        "http://other:8080",
        test_nonce(),
        &hello(&edge, ours()),
        &anchors(),
    )
    .unwrap_err();
    assert_eq!(r.code(), "wrongUrl");

    let r = introduce(gateway_url(), "ffff", &hello(&edge, ours()), &anchors()).unwrap_err();
    assert_eq!(r, Refusal::NonceSignature);

    let mut no_roots = anchors();
    no_roots.tpm_roots_mut().clear();
    let r = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge, ours()),
        &no_roots,
    )
    .unwrap_err();
    assert_eq!(r.code(), "unknownTpm");

    let mut none = anchors();
    none.payouts_mut().clear();
    let r = introduce(
        gateway_url(),
        test_nonce(),
        &hello(&edge, BTreeMap::new()),
        &none,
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
    )
    .unwrap();
    assert_eq!(*intro.tls_key(), tls_key());

    // A machine in between that ends TLS itself names its own key.
    let mut swapped = hello(&edge, ours());
    swapped.set_tls_key("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".into());
    let r = introduce(gateway_url(), test_nonce(), &swapped, &anchors()).unwrap_err();
    assert_eq!(r, Refusal::NonceSignature);

    let mut garbled = hello(&edge, ours());
    garbled.set_tls_key("not a pin".into());
    let r = introduce(gateway_url(), test_nonce(), &garbled, &anchors()).unwrap_err();
    assert_eq!(r.code(), "malformed");
}
