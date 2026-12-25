use super::*;

// ── The option document and the configuration repository ───────────

#[test]
fn apply_commits_with_a_message_naming_the_setting() {
    let mut f = FakeLosos::new();
    let out = cmd_apply(
        &mut f,
        "{ ... }:\n{\n  losos.sharingMyStorage = false;\n  losos.hostName = \"box2\";\n}\n",
    )
    .unwrap();
    assert_eq!(f.commits().len(), 2, "{:?}", *f.commits());
    let c = f.commits().last().unwrap();
    assert_eq!(out["commit"], *c.sha());
    assert!(
        c.subject().starts_with("Change hostName"),
        "the subject names the setting: {}",
        c.subject()
    );
    assert!(
        c.body().contains("losos.hostName: \"losos\" -> \"box2\""),
        "{}",
        c.body()
    );
    assert!(!f.quirk(crate::fake::Quirk::Dirty));
}

#[test]
fn change_and_reset_commit_too() {
    let mut f = FakeLosos::new();
    cmd_change(&mut f, Mode::Mesh).unwrap();
    assert_eq!(
        *f.commits().last().unwrap().subject(),
        "Change sharingMyStorage"
    );
    let out = cmd_factory_reset(&mut f).unwrap();
    assert_eq!(
        *f.commits().last().unwrap().subject(),
        "Reset sharingMyStorage"
    );
    assert_eq!(out["commit"], *f.commits().last().unwrap().sha());
    // A reset of a box already at the defaults has nothing to commit and
    // says so, rather than failing.
    let out = cmd_factory_reset(&mut f).unwrap();
    assert_eq!(out["commit"], Value::Null);
}

#[test]
fn a_failed_commit_does_not_refuse_the_apply() {
    // The fake cannot fail a commit; the real one can (git missing from the
    // unit path). `commit_settings` logs and answers null — assert the
    // contract on the one path the fake does model: nothing to commit.
    let mut f = FakeLosos::new();
    f.set_quirk(crate::fake::Quirk::Dirty, false);
    let body = f.read_overrides().unwrap();
    let out = cmd_apply(&mut f, &body).unwrap();
    assert_eq!(out["commit"], Value::Null);
    assert!(f.spawned(), "the rebuild still runs");
}

#[test]
fn apply_is_gated_by_the_option_document() {
    let mut f = Doc::sampled(FakeLosos::new());
    let err = cmd_apply(&mut f, "{ losos.repos.enable = \"yes\"; }").unwrap_err();
    let rejected = err
        .downcast_ref::<crate::options::Rejected>()
        .expect("typed, so the HTTP layer answers 400");
    assert_eq!(
        *rejected.value(),
        "losos.repos.enable must be true or false"
    );
    assert!(!f.spawned(), "a refused apply rebuilds nothing");
    assert_eq!(f.commits().len(), 1, "and commits nothing");

    let err = cmd_apply(&mut f, "{ losos.tpm.enable = false; }").unwrap_err();
    assert!(err.downcast_ref::<crate::options::Rejected>().is_some());

    cmd_apply(&mut f, "{ losos.repos.enable = false; }").unwrap();
    assert!(f.spawned());
}

#[test]
fn a_box_without_the_document_keeps_the_first_gate_only() {
    let mut f = FakeLosos::new();
    cmd_apply(&mut f, "{ losos.anything = \"goes\"; }").unwrap();
    assert!(f.spawned());
    let out = cmd_options(&mut f).unwrap();
    assert_eq!(out["available"], false);
    assert_eq!(out["options"], json!([]));
}

#[test]
fn options_joins_what_overrides_sets() {
    let mut f = Doc::sampled(FakeLosos::new());
    cmd_apply(&mut f, "{ losos.repos.enable = false; }").unwrap();
    let out = cmd_options(&mut f).unwrap();
    assert_eq!(out["available"], true);
    let opts = out["options"].as_array().unwrap();
    let fe = opts.iter().find(|o| o["name"] == "repos.enable").unwrap();
    assert_eq!(fe["set"], "false");
    assert_eq!(fe["editor"]["kind"], "bool");
    let hn = opts.iter().find(|o| o["name"] == "hostName").unwrap();
    assert_eq!(hn["set"], Value::Null);
}

#[test]
fn config_reports_off_with_no_repository_configured() {
    let mut f = FakeLosos::new();
    let out = cmd_config(&mut f).unwrap();
    assert_eq!(out["enabled"], false);
    assert_eq!(out["sync"]["state"], "off");
    assert_eq!(out["head"]["sha"], FakeLosos::sha(0));
    assert_eq!(out["log"][0]["subject"], "losos install");
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "off");
    assert_eq!(*f.pushed(), [] as [std::string::String; 0]);
    // No mirror, either: autoprovision is off on this box.
    assert_eq!(out["mesh"], serde_json::Value::Null);
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(out["folder"], serde_json::Value::Null);
    assert_eq!(*f.mesh_report().as_ref().unwrap().state(), Word::Off);
}
