use super::wait_for_host;
use losos_install_core::Keyfile;
use std::time::Duration;

#[test]
fn keyfile_survives_bash_command_substitution() {
    // Every byte value, including NUL and newline, which bash's
    // `$(cat file)` would drop; the written text must carry none.
    let random: Vec<u8> = (0..=255u8).cycle().take(Keyfile::Random.count()).collect();
    let text = Keyfile::text(&random);
    assert_eq!(text.len(), 2 * Keyfile::Random.count());
    assert!(text.bytes().all(|b| b.is_ascii_hexdigit()), "{text}");
    // What `echo -n "$(cat file)"` hands cryptsetup at format time.
    let as_bash_sees_it: String = text.chars().filter(|&c| c != '\0').collect();
    assert_eq!(as_bash_sees_it.trim_end_matches('\n'), text);
    // And it is the random bytes, not a constant.
    assert_ne!(Keyfile::text(&[1, 2, 3]), Keyfile::text(&[3, 2, 1]));
}

#[test]
fn a_generated_keyfile_is_hex_owner_only_and_left_alone_when_present() {
    use std::os::unix::fs::PermissionsExt;
    // No tempfile crate in this crate's dev-dependencies (a Cargo.lock
    // change means a new cargoHash); a pid-named dir under $TMPDIR does.
    let dir = std::env::temp_dir().join(format!("losos-keyfile-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("keys").join("persist-keyfile");
    Keyfile::create(&path, &mut std::fs::File::open("/dev/urandom").unwrap()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.len(), 2 * Keyfile::Random.count());
    assert!(text.bytes().all(|b| b.is_ascii_hexdigit()), "{text}");
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        std::fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    // A second run keeps the key the volume was formatted with.
    Keyfile::create(&path, &mut std::fs::File::open("/dev/urandom").unwrap()).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn wait_for_host_gives_up_with_a_clear_message() {
    // .invalid is reserved (RFC 6761) and never resolves.
    let err = wait_for_host("losos.invalid", Duration::ZERO, |_| {}).unwrap_err();
    assert!(err.to_string().contains("no network"), "{err}");
}

#[test]
fn wait_for_host_returns_at_once_for_a_literal_address() {
    wait_for_host("127.0.0.1", Duration::ZERO, |_| {}).unwrap();
}
