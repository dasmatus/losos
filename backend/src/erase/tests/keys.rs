use super::*;

#[test]
fn bought_storage_is_keyed_from_the_recovery_code_and_kept() {
    let mut f = FakeLosos::new();
    f.state_mut().set_claimed(true);
    // No edge: nothing to keep backups on.
    let err = cmd_backup_target_bought(&mut f, "ord_ab12").unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some());

    f.set_market_config(crate::market::Config::from_parts(
        "https://register.example.org",
        "mattbox",
        "/var/secrets/losos-proxy-token",
    ));
    f.market_routes_mut().insert(
        "POST /market/storage-door".to_string(),
        (204, String::new()),
    );
    let err = cmd_backup_target_bought(&mut f, "ord_AB12").unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some());

    let out = cmd_backup_target_bought(&mut f, "ord_ab12").unwrap();
    assert_eq!(out["keyed"], true);
    assert_eq!(out["target"]["bought"]["order"], "ord_ab12");
    let code = f.recovery_code().unwrap().into_code();
    let door = Door::key(&Door::new("ord_ab12").secret(&code));
    assert!(f.market_ops().iter().any(|op| matches!(
        op,
        crate::market::Op::StorageDoor { order_id, door: d } if order_id == "ord_ab12" && *d == door
    )));
    let target = f.backup_target().clone().unwrap();
    assert_eq!(
        target.repository(),
        "rest:https://register.example.org/market/storage/ord_ab12/"
    );

    // Another box's order: the edge says no, and the target stays for a
    // restore.
    f.market_routes_mut().insert(
        "POST /market/storage-door".to_string(),
        (404, "not found".to_string()),
    );
    let out = cmd_backup_target_bought(&mut f, "ord_cd34").unwrap();
    assert_eq!(out["keyed"], false);
    assert_eq!(
        *f.backup_target()
            .as_ref()
            .unwrap()
            .bought()
            .as_ref()
            .unwrap()
            .order(),
        "ord_cd34"
    );

    // No official edge in reach: nothing is sent, and the choice stays.
    f.edge_mut().set_official(false);
    let asked = f.market_ops().len();
    let out = cmd_backup_target_bought(&mut f, "ord_ef56").unwrap();
    assert_eq!(out["keyed"], false);
    assert_eq!(f.market_ops().len(), asked);
    assert_eq!(
        *f.backup_target()
            .as_ref()
            .unwrap()
            .bought()
            .as_ref()
            .unwrap()
            .order(),
        "ord_ef56"
    );
}

#[test]
fn a_restore_takes_the_code_by_file_and_applies_the_settings_it_brought() {
    let mut f = with_bucket();
    let err = cmd_restore(&mut f, "nope").unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some());
    cmd_restore(&mut f, &recovery_code().to_uppercase()).unwrap();
    assert_eq!(f.restore_code().as_deref(), Some(recovery_code()));
    assert_eq!(*f.units_started(), vec!["losos-restore-job-0".to_string()]);
    f.set_restored_overrides(Some(crate::overrides::Overrides::shipped().replace(
        "losos.hostName = \"losos\";",
        "losos.hostName = \"kitchen\";",
    )));
    f.set_unit_poll(Poll::Done(0));
    tick(&mut f).unwrap();
    assert_eq!(
        *f.state().backup_job().as_ref().unwrap().state(),
        JobState::Done
    );
    // The code does not outlive the job.
    assert_eq!(*f.restore_code(), None);
    // The settings came back through a rebuild.
    assert!(f.config().iter().any(|l| l.contains("\"kitchen\"")));
    assert!(f.spawned());
    assert_eq!(
        f.state().rebuild().as_ref().unwrap().state(),
        RebuildState::Building
    );
}

#[test]
fn a_failed_restore_drops_the_code_too() {
    let mut f = with_bucket();
    cmd_restore(&mut f, recovery_code()).unwrap();
    f.set_backup_log("Fatal: wrong password or no key found".into());
    f.set_unit_poll(Poll::Done(1));
    tick(&mut f).unwrap();
    let job = f.state().backup_job().as_ref().unwrap();
    assert_eq!(
        *job.message(),
        "the recovery code does not open this backup"
    );
    assert_eq!(*f.restore_code(), None);
    assert!(!f.spawned());
}

#[test]
fn the_secret_is_kept_when_the_form_leaves_it_out() {
    let mut f = with_bucket();
    let out = cmd_backup_target(
        &mut f,
        crate::backup::TargetInput {
            endpoint: "https://s3.example.org".into(),
            bucket: "renamed".into(),
            access_key_id: "AKIDEXAMPLE".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(out["target"]["bucket"], "renamed");
    assert_eq!(out["target"]["hasSecret"], true);
    assert!(!out.to_string().contains("secretEXAMPLE"));
    assert_eq!(
        f.backup_target()
            .as_ref()
            .unwrap()
            .bucket()
            .secret_access_key,
        "secretEXAMPLE"
    );
}
