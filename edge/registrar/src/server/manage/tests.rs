use super::*;

#[test]
fn only_plain_routes_are_relayed() {
    assert!(plain_route("apps"));
    assert!(plain_route("apps/install"));
    assert!(plain_route("cloud/apps.json"));
    assert!(!plain_route(""));
    assert!(!plain_route("../setup/claim"));
    assert!(!plain_route("apps/../people"));
    assert!(!plain_route("apps//install"));
    assert!(!plain_route("apps/%2e%2e"));
    assert!(!plain_route("apps?x=1"));
}

#[test]
fn only_plain_queries_are_relayed() {
    assert!(plain_query("q=losos%20news&page=2"));
    assert!(plain_query(""));
    // What encodeURIComponent leaves as it is.
    assert!(plain_query("q=it%27s(a)*!"));
    assert!(plain_query("q=it's(a)*!"));
    assert!(!plain_query("q=a#frag"));
    assert!(!plain_query("q=a b"));
    assert!(!plain_query("q=@evil.example/"));
    assert!(!plain_query(&"a".repeat(513)));
}

#[test]
fn a_key_is_made_once_and_kept() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("losos-manage-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("manage-key");
    let first = load_or_make_key(&file).unwrap();
    assert_eq!(first.len(), 64);
    assert_eq!(load_or_make_key(&file).unwrap(), first);
    assert_eq!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
    std::fs::write(&file, "not a key").unwrap();
    assert!(load_or_make_key(&file).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
