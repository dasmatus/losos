use super::*;

#[test]
fn urls_get_one_spelling() {
    assert_eq!(normalize_url("Box.Local").unwrap(), "https://box.local");
    assert_eq!(
        normalize_url("https://BOX.local:443/").unwrap(),
        "https://box.local"
    );
    assert_eq!(
        normalize_url("http://192.168.1.4:8080/x/").unwrap(),
        "http://192.168.1.4:8080/x"
    );
    assert!(normalize_url("ftp://box").is_err());
    assert!(normalize_url("https://me:pw@box").is_err());
}

#[test]
fn fingerprints_group_and_compare() {
    assert_eq!(group_fingerprint("3f2a9c1e0b7d"), "3F2A 9C1E 0B7D");
    assert!(same_fingerprint("3F2A 9C1E", "3f2a9c1e"));
}

#[test]
fn a_record_from_before_the_tls_pin_still_reads() {
    let old = r#"{"url":"https://box.local","kind":"box","fingerprint":"AB","publicKey":"k","token":"t","keyFingerprint":"CD"}"#;
    let record: HostRecord = serde_json::from_str(old).unwrap();
    assert_eq!(record.tls_pin, None);
    assert_eq!(record.access_token, None);
    assert!(!record.login_session());
    assert!(!serde_json::to_string(&record).unwrap().contains("tlsPin"));
}

#[test]
fn an_old_access_token_is_a_legacy_box_sign_in() {
    let mut record: HostRecord = serde_json::from_str(
            r#"{"url":"https://box.local","kind":"box","fingerprint":"AB","publicKey":"k","token":"losos_pat_0123abcd_00112233445566778899aabbccddeeff00112233","keyFingerprint":"CD"}"#,
        )
        .unwrap();
    assert!(record.legacy_box());
    record.access_token = Some("authelia_at_a.b".into());
    record.refresh_token = Some("authelia_rt_a.b".into());
    assert!(record.login_session());
    assert!(!record.legacy_box());
}
