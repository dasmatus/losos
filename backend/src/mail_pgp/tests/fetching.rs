use super::*;

#[test]
fn a_kept_key_is_sealed_published_and_taken_back() {
    let (keys, jar, _, dir) = store("keep");
    let k = key("Eva <eva@mattbox.home.arpa>", Some("long passphrase"));
    let locked = k.to_armored_string(ArmorOptions::default()).unwrap();
    let own = check_own(&armored_public(&k), &locked, "eva@mattbox.home.arpa").unwrap();
    keys.set("eva", &own, Some(crate::credentials::Key::Tpm2))
        .unwrap();

    // Sealed, not left as it came.
    let on_disk = std::fs::read(dir.join("keys/eva/locked.cred")).unwrap();
    assert_eq!(on_disk, b"sealed");
    assert!(!dir.join("keys/eva/locked.asc").exists());
    assert_eq!(jar.0.lock().unwrap().len(), 1);
    let mine = keys.mine("eva").unwrap().unwrap();
    assert_eq!(*mine.locked_key(), locked);
    assert_eq!(*mine.sealed(), Some(crate::credentials::Key::Tpm2));
    assert_eq!(*mine.fingerprint(), *own.public.facts.fingerprint());

    // In both WKD layouts, readable by nginx, with a policy file.
    let hash = Wkd::hash("eva");
    for root in ["wkd", "wkd/mattbox.home.arpa"] {
        let file = dir.join(root).join("hu").join(&hash);
        assert_eq!(std::fs::read(&file).unwrap(), own.public.binary());
        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o644);
        assert!(dir.join(root).join("policy").exists());
    }

    // Another person on the box finds it, and only the box is asked.
    let found = keys
        .find("adam", "EVA@mattbox.home.arpa", Vec::new)
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].source(), Source::Box);

    keys.remove("eva").unwrap();
    assert!(keys.mine("eva").unwrap().is_none());
    assert!(!dir.join("wkd/hu").join(&hash).exists());
    assert!(keys
        .find("adam", "eva@mattbox.home.arpa", Vec::new)
        .unwrap()
        .is_empty());
}
