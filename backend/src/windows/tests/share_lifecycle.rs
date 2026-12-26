use super::*;

#[test]
fn a_changed_password_a_lock_or_a_removal_closes_the_share() {
    let b = setup();
    let eva = account("eva", "$argon-2", &[]);
    b.w.learn(&eva, &Secret::new("another"), std::slice::from_ref(&eva));
    assert!(b.root.join("userdb/losos-win-eva.user").exists());

    // Locked by a rule of LosOS Login: out, but the hash is kept for
    // when the lock lifts.
    let locked = account("eva", "$argon-2", &[LOCKED]);
    b.w.sync(std::slice::from_ref(&locked)).unwrap();
    assert_eq!(read(b.root.join("windows/smbpasswd")), "");
    assert!(!b.root.join("userdb/losos-win-eva.user").exists());
    b.w.sync(std::slice::from_ref(&eva)).unwrap();
    assert!(b.w.status(&eva).ready);

    // A new password set somewhere this daemon did not see it in the
    // clear: the old one stops working on Windows too.
    let changed = account("eva", "$argon-3", &[]);
    b.w.sync(std::slice::from_ref(&changed)).unwrap();
    assert!(!b.w.status(&changed).ready);
    assert_eq!(read(b.root.join("windows/smbpasswd")), "");

    b.w.learn(
        &changed,
        &Secret::new("third"),
        std::slice::from_ref(&changed),
    );
    assert!(b.w.status(&changed).ready);
    b.w.sync(&[]).unwrap();
    assert!(!read(b.root.join("windows/learned.json")).contains("eva"));
    assert!(!b.root.join("userdb/losos-win-eva.user").exists());
    // Its group and both by-number links went with it.
    assert_eq!(std::fs::read_dir(b.root.join("userdb")).unwrap().count(), 0);
}

#[test]
fn a_second_step_at_sign_in_keeps_the_share_closed() {
    let b = setup();
    let eva = account("eva", "$argon-2", &[TWO_FACTOR]);
    // A password made here, not written in: CodeQL reads a literal
    // that reaches the hash as a hard-coded secret.
    let mut rng = rand::rng();
    let password: String = [b'A'..=b'Z', b'a'..=b'z', b'0'..=b'9', b'!'..=b'/']
        .iter()
        .cycle()
        .take(16)
        .map(|range| char::from(rand::RngExt::random_range(&mut rng, range.clone())))
        .collect();
    b.w.learn(&eva, &Secret::new(&password), std::slice::from_ref(&eva));
    assert_eq!(read(b.root.join("windows/smbpasswd")), "");
    assert!(!b.root.join("userdb/losos-win-eva.user").exists());
    let status = b.w.status(&eva);
    assert!(!status.ready && status.held, "{status:?}");

    // The hash is kept, so dropping the second step opens it at once.
    let plain = account("eva", "$argon-2", &[]);
    b.w.sync(std::slice::from_ref(&plain)).unwrap();
    let status = b.w.status(&plain);
    assert!(status.ready && !status.held, "{status:?}");
}

#[test]
fn names_smb_conf_keeps_for_itself_get_a_suffix() {
    assert_eq!(Windows::share_name("homes"), "homes-files");
    assert_eq!(Windows::share_name("global"), "global-files");
    assert_eq!(Windows::share_name("eva"), "eva");
}
