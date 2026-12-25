use super::*;

#[test]
fn headers_carry_names_up_to_255_bytes() {
    assert_eq!(header("a").unwrap(), b"\x01a");
    assert!(header("").is_none());
    assert!(header(&"x".repeat(256)).is_none());
    assert_eq!(header(&"x".repeat(255)).unwrap().len(), 256);
}

#[test]
fn pins_are_64_hex_characters() {
    let hex = "00ff".repeat(16);
    assert_eq!(parse_pin(&hex).unwrap()[..2], [0x00, 0xff]);
    assert_eq!(parse_pin(&format!("{hex}\n")).unwrap()[1], 0xff);
    assert!(parse_pin("abc").is_none());
    assert!(parse_pin(&"zz".repeat(32)).is_none());
}

#[test]
fn the_identity_is_made_once_and_kept() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("losos-tunnel-id-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let first = TunnelIdentity::load_or_make_identity(&dir).unwrap().pin();
    let again = TunnelIdentity::load_or_make_identity(&dir).unwrap().pin();
    assert_eq!(first, again);
    let written = std::fs::read_to_string(dir.join("pin")).unwrap();
    assert_eq!(written.trim(), first);
    let mode = std::fs::metadata(dir.join("key.der"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    std::fs::remove_dir_all(&dir).unwrap();
}
