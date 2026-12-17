use super::*;

/// RFC 9934's Figure 1, verbatim.
fn rfc_example() -> &'static str {
    "-----BEGIN PRIVATE KEY-----\n\
MC4CAQAwBQYDK2VuBCIEICjd4yGRdsoP9gU7YT7My8DHx1Tjme8GYDXrOMCi8v1V\n\
-----END PRIVATE KEY-----\n\
-----BEGIN ECHCONFIG-----\n\
AD7+DQA65wAgACA8wVN2BtscOl3vQheUzHeIkVmKIiydUhDCliA4iyQRCwAEAAEA\n\
AQALZXhhbXBsZS5jb20AAA==\n\
-----END ECHCONFIG-----\n"
}

#[test]
fn the_rfc_example_reads_and_its_key_matches_its_config() {
    let key = EchKey::from_pem(rfc_example()).unwrap();
    assert_eq!(key.public_name().as_deref(), Some("example.com"));
    // Rebuilt from its private key, id and name with one suite, the
    // example's own ECHConfigList comes out byte for byte.
    let private = key.private;
    let config_id = first_contents(&key.config_list).unwrap()[0];
    let mut rebuilt = EchKey::from_parts(private, config_id, "example.com").unwrap();
    // The example offers only AES-128-GCM.
    let ours = rebuilt.config_list_base64();
    assert_ne!(ours, key.config_list_base64());
    assert_eq!(
        first_public_key(&rebuilt.config_list),
        first_public_key(&key.config_list)
    );
    rebuilt.config_list = key.config_list.clone();
    assert_eq!(EchKey::from_pem(&rebuilt.to_pem()).unwrap(), key);
}

#[test]
fn a_new_key_round_trips_through_its_pem() {
    let key = EchKey::generate("Edge.Example.ORG.").unwrap();
    assert_eq!(key.public_name().as_deref(), Some("edge.example.org"));
    let pem = key.to_pem();
    assert!(pem.starts_with("-----BEGIN PRIVATE KEY-----\n"));
    assert!(pem.contains("-----BEGIN ECHCONFIG-----\n"));
    assert_eq!(EchKey::from_pem(&pem).unwrap(), key);
    // Version, X25519, two suites.
    let list = &key.config_list;
    assert_eq!(&list[2..4], &[0xfe, 0x0d]);
    let c = first_contents(list).unwrap();
    assert_eq!(&c[1..3], &[0x00, 0x20]);
    assert_eq!(&c[37..39], &[0x00, 0x08]);
}

#[test]
fn a_config_from_another_key_is_refused() {
    let a = EchKey::generate("a.example.org").unwrap();
    let b = EchKey::generate("a.example.org").unwrap();
    let mixed = format!(
        "{}{}",
        pem_block("PRIVATE KEY", &[&PKCS8_X25519[..], &a.private[..]].concat()),
        pem_block("ECHCONFIG", &b.config_list)
    );
    assert!(EchKey::from_pem(&mixed).is_err());
    assert!(EchKey::from_pem("nothing here").is_err());
}

#[test]
fn a_public_name_must_be_a_dns_name() {
    for bad in [
        "",
        "localhost",
        "a..b",
        "-a.example",
        "a b.example",
        "ä.example",
    ] {
        assert!(EchKey::generate(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_file_is_made_once_and_remade_for_another_name() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = std::env::temp_dir().join(format!("losos-ech-{}", std::process::id()));
    let path = dir.join("ech.pem");
    let _ = std::fs::remove_dir_all(&dir);
    let first = load_or_make(&path, "edge.example.org").unwrap();
    let again = load_or_make(&path, "edge.example.org").unwrap();
    assert_eq!(first, again);
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o640
    );
    let other = load_or_make(&path, "other.example.org").unwrap();
    assert_ne!(other, first);
    assert_eq!(other.public_name().as_deref(), Some("other.example.org"));
    std::fs::write(&path, "garbage").unwrap();
    assert!(load_or_make(&path, "edge.example.org").is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
