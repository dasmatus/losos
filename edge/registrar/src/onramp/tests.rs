use super::*;

#[tokio::test]
async fn the_purchase_is_offered_only_once_key_and_token_are_sealed() {
    let dir = std::env::temp_dir().join(format!("losos-onramp-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = |name: &str| dir.join(name).to_string_lossy().into_owned();
    let onramp = Onramp::open(OnrampOpts {
        api_url: "https://api.example".into(),
        client_id: "client".into(),
        key_file: path("key"),
        token_file: path("token"),
        webhook_key: vec![],
        state_file: path("onramp.json"),
    })
    .await
    .unwrap();
    // Missing files, then systemd's fallback word, then real values.
    assert!(!onramp.configured().await);
    std::fs::write(path("key"), "unsealed").unwrap();
    std::fs::write(path("token"), "unsealed").unwrap();
    assert!(!onramp.configured().await);
    std::fs::write(path("key"), "-----BEGIN PRIVATE KEY-----\nAAAA\n").unwrap();
    assert!(!onramp.configured().await, "the token is still unsealed");
    std::fs::write(path("token"), "token\n").unwrap();
    assert!(onramp.configured().await);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn amounts_are_euros_with_two_decimals_in_range() {
    assert_eq!(normalize_euros("50").as_deref(), Some("50"));
    assert_eq!(normalize_euros(" 050.00 ").as_deref(), Some("50"));
    assert_eq!(normalize_euros("25.5").as_deref(), Some("25.5"));
    assert_eq!(normalize_euros("25.05").as_deref(), Some("25.05"));
    assert_eq!(normalize_euros("100000").as_deref(), Some("100000"));
    for bad in [
        "",
        "0.99",
        "100000.01",
        "1,5",
        "1.",
        ".5",
        "1.234",
        "-5",
        "1e3",
        "abc",
    ] {
        assert_eq!(normalize_euros(bad), None, "{bad}");
    }
}

#[test]
fn addresses_are_evm_addresses() {
    assert_eq!(
        normalize_address("0xF39Fd6e51aad88F6F4ce6aB8827279cffFb92266").as_deref(),
        Some("0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266")
    );
    assert_eq!(
        normalize_address("f39fd6e51aad88f6f4ce6ab8827279cfffb92266"),
        None
    );
    assert_eq!(normalize_address("0x1234"), None);
}

#[test]
fn only_binance_checkout_links_are_handed_on() {
    assert!(binance_link(
        "https://app.binance.com/uni-qr/qccnt?merchantCode=x"
    ));
    assert!(binance_link("https://www.binance.com/en/connect"));
    for bad in [
        "http://app.binance.com/x",
        "https://binance.com.evil.example/x",
        "https://evilbinance.com/x",
        "https://user@app.binance.com/x",
        "https://app.binance.com:8443/x",
        "javascript:alert(1)",
    ] {
        assert!(!binance_link(bad), "{bad}");
    }
}

#[test]
fn the_api_origin_is_https_or_a_loopback_stand_in() {
    assert!(api_url_ok("https://api.example.binance.com"));
    assert!(api_url_ok("http://127.0.0.1:12112"));
    assert!(!api_url_ok("http://api.example.com"));
    assert!(!api_url_ok("https://key@api.example.com"));
    assert!(!api_url_ok("https://api.example.com/papi"));
}

#[test]
fn binance_statuses_map_to_what_the_box_says() {
    assert_eq!(Stage::from_status(0), Stage::Open);
    assert_eq!(Stage::from_status(1), Stage::Paying);
    assert_eq!(Stage::from_status(2), Stage::Sending);
    assert_eq!(Stage::from_status(11), Stage::Sending);
    assert_eq!(Stage::from_status(20), Stage::Done);
    assert_eq!(Stage::from_status(96), Stage::Kept);
    assert_eq!(Stage::from_status(97), Stage::Failed);
    assert!(Stage::Done.is_final() && Stage::Kept.is_final() && Stage::Failed.is_final());
    assert!(!Stage::Sending.is_final());
}

#[test]
fn a_der_walk_finds_the_rsa_key_in_an_spki() {
    // SEQUENCE { SEQUENCE { OID, NULL }, BIT STRING { 0, SEQUENCE {} } }
    let spki = [
        0x30, 0x0e, 0x30, 0x07, 0x06, 0x03, 0x2a, 0x86, 0x48, 0x05, 0x00, 0x03, 0x03, 0x00, 0x30,
        0x00,
    ];
    assert_eq!(Rsa::spki_rsa_key(&spki), Some(&[0x30, 0x00][..]));
    assert_eq!(Rsa::spki_rsa_key(&[0x30, 0x05, 0x00]), None);
    // An empty SEQUENCE is no key; a 1024-bit modulus and an exponent are.
    assert!(!Rsa::rsa_public_key(&[0x30, 0x00]));
    let mut key = vec![0x30, 0x81, 0x87, 0x02, 0x81, 0x81, 0x00];
    key.extend([0xc5; 128]);
    key.extend([0x02, 0x01, 0x03]);
    assert!(Rsa::rsa_public_key(&key));
    key.push(0x00);
    assert!(!Rsa::rsa_public_key(&key), "trailing bytes");
    assert!(parse_public_key("not a key").is_none());
}
