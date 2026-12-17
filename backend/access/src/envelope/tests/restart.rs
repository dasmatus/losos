use super::*;

#[test]
fn the_host_key_survives_a_restart() {
    let dir = std::env::temp_dir().join(format!("losos-access-{}", std::process::id()));
    let path = dir.join("host-key.asc");
    let _ = std::fs::remove_dir_all(&dir);
    let first = HostKey::load_or_create(&path, "LosOS box test").unwrap();
    let second = HostKey::load_or_create(&path, "LosOS box test").unwrap();
    assert_eq!(first.fingerprint(), second.fingerprint());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    std::fs::write(&path, "garbage").unwrap();
    assert!(HostKey::load_or_create(&path, "x").is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_ring_takes_several_blocks_and_drops_duplicates() {
    let a = HostKey::generate("a").unwrap();
    let b = HostKey::generate("b").unwrap();
    let text = format!(
        "{}\n{}\n{}",
        a.armored_public(),
        b.armored_public(),
        a.armored_public()
    );
    let ring = Keyring::parse(&text).unwrap();
    assert_eq!(ring.keys().len(), 2);
    assert!(ring.get(&a.fingerprint().to_lowercase()).is_some());
    assert!(Keyring::parse("").unwrap().is_empty());
    assert!(Keyring::parse("-----BEGIN PGP PUBLIC KEY BLOCK-----\nnope").is_err());
}
