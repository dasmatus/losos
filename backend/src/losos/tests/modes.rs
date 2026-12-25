use super::*;

/// Every assertion below mirrors a case from the Haskell `test/Spec.hs`,
/// so the port is checked against the behaviour that shipped.

#[test]
fn change_mesh_flips_sharing_marks_building_and_spawns() {
    let mut f = FakeLosos::new();
    let out = cmd_change(&mut f, Mode::Mesh).unwrap();
    assert_eq!(out["job"], "job-0");
    let s = f.state().clone();
    assert_eq!(s.mode(), Mode::Mesh);
    assert!(s.sharing());
    let rb = s.rebuild().as_ref().unwrap();
    assert_eq!(rb.state(), RebuildState::Building);
    assert_eq!(rb.progress(), 0);
    assert!(f.spawned());
}

#[test]
fn change_local_rewrites_the_config_line_to_false() {
    let mut f = FakeLosos::new();
    cmd_change(&mut f, Mode::Local).unwrap();
    assert!(f
        .config()
        .iter()
        .any(|l| l.contains("losos.sharingMyStorage = false;")));
}

/// `change` and `apply` must agree on the file, or the Storage toggle in
/// the admin UI (apply) and the CLI/D-Bus road (change) each think they
/// own the box. The fake holds one `overrides.nix`; a change must be
/// visible to `settings`, which reads that file, and must leave every
/// other assignment where `apply` put it.
#[test]
fn change_patches_the_overrides_file_that_settings_reads() {
    let mut f = FakeLosos::new();
    cmd_apply(
        &mut f,
        "{ ... }:\n{\n  losos.sharingMyStorage = false;\n  losos.hostName = \"kept\";\n}\n",
    )
    .unwrap();
    cmd_change(&mut f, Mode::Mesh).unwrap();
    let settings = cmd_settings(&mut f).unwrap();
    assert_eq!(settings["sharingMyStorage"], true);
    assert_eq!(settings["hostName"], "kept");
    assert_eq!(
        f.config().len(),
        5,
        "change rewrote more than one line: {:?}",
        *f.config()
    );
}

#[test]
fn status_reports_idle_then_building() {
    let mut f = FakeLosos::new();
    assert_eq!(cmd_status(&mut f).unwrap()["state"], "idle");
    cmd_change(&mut f, Mode::Mesh).unwrap();
    assert_eq!(cmd_status(&mut f).unwrap()["state"], "building");
}

#[test]
fn status_while_building_shows_the_live_log_tail() {
    let mut f = FakeLosos::new();
    f.set_log(vec!["copying path '/nix/store/abc-bash'".to_string()]);
    cmd_change(&mut f, Mode::Mesh).unwrap();
    let out = cmd_status(&mut f).unwrap();
    assert_eq!(out["message"], "copying path '/nix/store/abc-bash'");
    // the log tail must not fabricate progress
    assert_eq!(out["progress"], 0);
}

#[test]
fn status_carries_the_job_id_so_a_client_can_tell_rebuilds_apart() {
    let mut f = FakeLosos::new();
    // Idle: no job to report.
    assert!(cmd_status(&mut f).unwrap().get("job").is_none());

    let ack = cmd_change(&mut f, Mode::Mesh).unwrap();
    let job = ack["job"].as_str().expect("change acks with a job id");
    let building = cmd_status(&mut f).unwrap();
    assert_eq!(building["job"], job, "status must name the running job");

    // And after it settles, so a client polling late still learns which
    // rebuild the terminal state belongs to.
    let end = losos_state_core::rebuild::Outcome::exited(0, "");
    let mut s = f.load_state().unwrap();
    s.set_rebuild(Some(
        Rebuild::build()
            .job(job.to_string())
            .state(end.state())
            .progress(end.progress())
            .message(end.message().clone())
            .done(),
    ));
    f.save_state(&s).unwrap();
    assert_eq!(cmd_status(&mut f).unwrap()["job"], job);
}
