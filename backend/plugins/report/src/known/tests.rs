use super::*;

#[test]
fn every_entry_loads_and_names_a_page() {
    let all = all();
    assert!(all.len() >= 3);
    for (known, when) in &all {
        assert!(!when.is_empty(), "{} has no phrases", known.id);
        assert!(known.title.iter().all(|t| !t.is_empty()), "{}", known.id);
        assert!(!known.page.starts_with('/'), "{}", known.page);
    }
}

#[test]
fn a_full_disk_is_documented_and_a_crash_message_is_not() {
    let k = documented("cp: error writing '/mnt/nix/store/x': No space left on device").unwrap();
    assert_eq!(k.page, "troubleshooting/out-of-room");
    assert_eq!(k.title_in("de"), "Kein Platz mehr");
    assert_eq!(
        documented("Main process exited, code=dumped, status=11/SEGV"),
        None
    );
    let k = documented("No network: cache.nixos.org did not resolve within 600s").unwrap();
    assert_eq!(k.id, "installer-no-network");
}
