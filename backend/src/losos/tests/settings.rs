use super::*;

#[test]
fn status_falls_back_to_the_stored_message_with_an_empty_log() {
    let mut f = FakeLosos::new();
    cmd_change(&mut f, Mode::Mesh).unwrap();
    assert_eq!(cmd_status(&mut f).unwrap()["message"], MSG_STARTED);
}

#[test]
fn settings_reports_the_committed_defaults() {
    let mut f = FakeLosos::new();
    let out = cmd_settings(&mut f).unwrap();
    assert_eq!(out["sharingMyStorage"], false);
    assert_eq!(out["hostName"], "losos");
    assert_eq!(out["proxyEnable"], false);
}

#[test]
fn apply_rewrites_overrides_spawns_and_returns_a_job() {
    let mut f = FakeLosos::new();
    let code = "{ ... }:\n{\n  losos.sharingMyStorage = false;\n  losos.hostName = \"box2\";\n}\n";
    let out = cmd_apply(&mut f, code).unwrap();
    assert_eq!(out["job"], "job-0");
    assert!(f
        .config()
        .iter()
        .any(|l| l.contains("losos.hostName = \"box2\";")));
    assert!(!f
        .config()
        .iter()
        .any(|l| l.contains("losos.sharingMyStorage = true;")));
    assert!(f.spawned());
}

#[test]
fn settings_reflects_an_applied_body() {
    let mut f = FakeLosos::new();
    let code = "{ ... }:\n{\n  losos.sharingMyStorage = false;\n  losos.hostName = \"box2\";\n  losos.edgeGateway.tunnel.enable = true;\n}\n";
    cmd_apply(&mut f, code).unwrap();
    let out = cmd_settings(&mut f).unwrap();
    assert_eq!(out["hostName"], "box2");
    assert_eq!(out["proxyEnable"], true);
}

#[test]
fn apply_honours_the_proxy_alias_and_drops_retired_lines() {
    let mut f = FakeLosos::new();
    cmd_apply(
        &mut f,
        "{ ... }:\n{\n  losos.cfd.enable = true;\n  losos.aio.apachePort = 1;\n  losos.keyring.enable = true;\n}\n",
    )
    .unwrap();
    assert_eq!(cmd_settings(&mut f).unwrap()["proxyEnable"], true);
    let file = f.read_overrides().unwrap();
    assert!(file.contains("losos.cfd.enable = true;"), "{file}");
    assert!(!file.contains("aio"), "{file}");
    assert!(!file.contains("keyring"), "{file}");
}

#[test]
fn factory_reset_restores_defaults_resets_state_and_acks() {
    let mut f = FakeLosos::new();
    cmd_apply(
        &mut f,
        "{ ... }:\n{\n  losos.sharingMyStorage = false;\n  losos.hostName = \"box2\";\n}\n",
    )
    .unwrap();
    let out = cmd_factory_reset(&mut f).unwrap();

    assert_eq!(out["reset"], true);
    // the job counter keeps running across commands in one session
    assert_eq!(out["job"], "job-1");
    // Every setting is back to its default but the name, which is the
    // box's address and stays, as chosen.
    let file = f.config().join("\n");
    assert_eq!(
        *crate::host_name::HostName::read_from(&file).value(),
        "box2"
    );
    assert_eq!(
        crate::host_name::HostName::shared_view(&file).trim(),
        Overrides::shipped().trim()
    );
    assert!(f.state().host_name_chosen());
    assert_eq!(f.state().mode(), Mode::Local);
    assert!(!f.state().sharing());
    assert!(f.spawned());
    assert_eq!(
        *f.state().rebuild().as_ref().unwrap().message(),
        MSG_RESET_STARTED
    );
}
