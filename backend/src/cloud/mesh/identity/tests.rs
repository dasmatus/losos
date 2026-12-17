use super::*;

#[test]
fn a_signature_checks_out_only_for_its_own_parts() {
    let id = Identity::ephemeral();
    let sig = id.sign(&[b"a", b"bc"]);
    assert!(verify(&id.public(), &[b"a", b"bc"], &sig));
    // Same bytes, cut differently.
    assert!(!verify(&id.public(), &[b"ab", b"c"], &sig));
    assert!(!verify(
        &Identity::ephemeral().public(),
        &[b"a", b"bc"],
        &sig
    ));
    assert!(!verify("not base64!", &[b"a"], &sig));
}

#[test]
fn the_key_survives_a_restart() {
    let dir = std::env::temp_dir().join(format!("losos-mesh-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("identity.pk8");
    let first = Identity::load_or_create(&path).unwrap().public();
    let second = Identity::load_or_create(&path).unwrap().public();
    assert_eq!(first, second);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn addresses() {
    assert_eq!(
        split_address("bob@boxb.example"),
        Some(("bob", "boxb.example"))
    );
    assert_eq!(split_address("a.b@x@boxb"), None);
    assert_eq!(split_address("bob@BoxB"), None);
    assert_eq!(split_address("bob@boxb:443"), None);
    assert_eq!(split_address("bob@boxb/path"), None);
    assert_eq!(split_address("@boxb"), None);
    assert_eq!(split_address("bob@"), None);
    assert!(random_id().bytes().all(|b| b.is_ascii_alphanumeric()));
    assert_ne!(random_id(), random_id());
}
