use super::*;

fn opts(dir: &Path) -> GatewayOpts {
    GatewayOpts {
        key_file: dir.join("edge.key").to_string_lossy().into(),
        settings_file: dir.join("settings.json").to_string_lossy().into(),
        measured_file: dir.join("measured.json").to_string_lossy().into(),
        tpm_dir: dir.join("tpm").to_string_lossy().into(),
        tcti: "device:/dev/null".into(),
        front_addr: None,
    }
}

fn scratch() -> PathBuf {
    let d = std::env::temp_dir().join(format!("losos-gw-{}", random_hex(8).unwrap()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[tokio::test]
async fn the_key_is_made_once_and_an_unclaimed_gateway_says_nothing() {
    let dir = scratch();
    let a = Gateway::open(opts(&dir)).unwrap();
    let b = Gateway::open(opts(&dir)).unwrap();
    assert_eq!(a.public_key(), b.public_key());
    assert_eq!(a.public_key().len(), 64);
    assert_eq!(a.hello(&"00".repeat(16)).await, Ok(None));
    assert!(a.owner().is_none());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nonces_are_bounded_hex() {
    assert!(nonce_ok(&"ab".repeat(16)));
    assert!(!nonce_ok("ab"));
    assert!(!nonce_ok(&"zz".repeat(16)));
    assert!(!nonce_ok(&"ab".repeat(65)));
}
