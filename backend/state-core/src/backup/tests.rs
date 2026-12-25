use super::*;

#[test]
fn the_door_secret_is_fixed_by_the_order_and_the_code() {
    let code = "0f8fad5b-d9cb-469f-a165-70867728950e";
    let door = Door { order: "ord_ab12" };
    let secret = door.secret(code);
    // `printf 'losos-backup-door\nord_ab12\n%s' CODE | sha256sum`, what
    // modules/backup.nix runs.
    assert_eq!(
        secret,
        "1cb11c44bb92be179a4d77ef9e9a12d4b891e46b9cad95ba2b2d7e35f28b95f2"
    );
    assert_eq!(secret, door.secret(&format!("{code}\n")));
    assert_ne!(secret, Door { order: "ord_ab13" }.secret(code));
    assert_eq!(Door::key(&secret).len(), 64);
    assert_eq!(
        Door::key("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn an_order_is_its_prefix_and_lowercase_hex() {
    assert!(Door::is_order("ord_ab12"));
    for bad in ["ord_", "ord_AB", "lst_ab", "ab12", "ord_ab/1"] {
        assert!(!Door::is_order(bad), "{bad}");
    }
}

#[test]
fn each_job_has_its_own_unit() {
    assert_eq!(Job::unit(Kind::Backup, "job-3"), "losos-backup-job-3");
    assert_eq!(Job::unit(Kind::Restore, "job-4"), "losos-restore-job-4");
}
