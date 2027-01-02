use super::*;

#[test]
fn only_plain_routes_are_relayed() {
    assert!(Relayed::route("apps"));
    assert!(Relayed::route("apps/install"));
    assert!(Relayed::route("cloud/apps.json"));
    assert!(!Relayed::route(""));
    assert!(!Relayed::route("../setup/claim"));
    assert!(!Relayed::route("apps/../people"));
    assert!(!Relayed::route("apps//install"));
    assert!(!Relayed::route("apps/%2e%2e"));
    assert!(!Relayed::route("apps?x=1"));
    assert!(!Relayed::route("people/managed/eva"));
}

#[test]
fn only_plain_queries_are_relayed() {
    assert!(Relayed::query("q=losos%20news&page=2"));
    assert!(Relayed::query(""));
    // What encodeURIComponent leaves as it is.
    assert!(Relayed::query("q=it%27s(a)*!"));
    assert!(Relayed::query("q=it's(a)*!"));
    assert!(!Relayed::query("q=a#frag"));
    assert!(!Relayed::query("q=a b"));
    assert!(!Relayed::query("q=@evil.example/"));
    assert!(!Relayed::query(&"a".repeat(513)));
}

#[test]
fn a_key_is_made_once_and_kept() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("losos-manage-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("manage-key");
    let first = key::ManageKey::load_or_make(&file).unwrap();
    assert_eq!(first.len(), 64);
    assert_eq!(key::ManageKey::load_or_make(&file).unwrap(), first);
    assert_eq!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    std::fs::write(&file, "not a key").unwrap();
    assert!(key::ManageKey::load_or_make(&file).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
