use super::*;

#[test]
fn sync_pushes_when_the_box_is_ahead() {
    let mut f = FakeLosos::new().with_config_repo();
    // The remote has nothing yet: first push.
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    assert_eq!(
        *f.pushed(),
        vec!["http://127.0.0.1:3000/notshared/losos-config.git"]
    );
    assert_eq!(*f.remote_commits(), vec![FakeLosos::sha(0)]);
    assert_eq!(out["repository"]["url"], "/repos/notshared/losos-config");
    assert_eq!(out["sync"]["remoteHead"], FakeLosos::sha(0));
    // In step: nothing to do.
    cmd_config_sync(&mut f).unwrap();
    assert_eq!(f.pushed().len(), 1);
    // An Apply moves the box ahead: pushed on the next run.
    cmd_apply(&mut f, "{ losos.hostName = \"box2\"; }").unwrap();
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(f.pushed().len(), 2);
    assert_eq!(f.remote_commits().len(), 2);
    assert!(out["sync"]["detail"]
        .as_str()
        .unwrap()
        .starts_with("Pushed "));
}

#[test]
fn sync_commits_what_was_left_uncommitted_before_pushing() {
    let mut f = FakeLosos::new().with_config_repo();
    f.set_quirk(crate::fake::Quirk::Dirty, true);
    cmd_config_sync(&mut f).unwrap();
    assert_eq!(f.commits().len(), 2);
    assert_eq!(
        *f.commits().last().unwrap().subject(),
        "Uncommitted changes"
    );
    assert_eq!(f.remote_commits().len(), 2);
}

/// A clone pushed a commit on top of the box's: it is fetched, gated,
/// taken, and the box rebuilds from it.
#[test]
fn sync_takes_a_pushed_commit_through_the_gates_and_rebuilds() {
    let mut f = Doc::sampled(FakeLosos::new().with_config_repo());
    cmd_config_sync(&mut f).unwrap();
    let pushed = "f".repeat(40);
    f.remote_commits_mut().push(pushed.clone());
    f.set_remote_overrides(Some(
        "{ ... }:\n{\n  losos.sharingMyStorage = true;\n  losos.repos.enable = false;\n}\n"
            .to_string(),
    ));
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    assert!(out["sync"]["detail"]
        .as_str()
        .unwrap()
        .starts_with("Took ffffffffff"));
    assert_eq!(*f.fast_forwarded(), vec![pushed.clone()]);
    assert_eq!(*f.commits().last().unwrap().sha(), pushed);
    assert!(f.spawned(), "the pushed configuration is rebuilt");
    assert_eq!(
        f.state().rebuild().as_ref().unwrap().state(),
        RebuildState::Building
    );
    // The working tree now carries the pushed overrides, which is what
    // `settings` reads.
    assert_eq!(cmd_settings(&mut f).unwrap()["sharingMyStorage"], true);
    assert!(f
        .read_overrides()
        .unwrap()
        .contains("losos.repos.enable = false;"));
    // Nothing was pushed back: the remote already has it.
    assert_eq!(f.pushed().len(), 1);
}

#[test]
fn sync_refuses_a_pushed_overrides_that_fails_the_gates() {
    let mut f = Doc::sampled(FakeLosos::new().with_config_repo());
    cmd_config_sync(&mut f).unwrap();
    let before = f.commits().last().unwrap().sha().clone();
    f.remote_commits_mut().push("e".repeat(40));
    // A hostname that would brick the box: the first gate.
    f.set_remote_overrides(Some("{ losos.hostName = \"my box\"; }".to_string()));
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "refused");
    assert!(out["sync"]["detail"].as_str().unwrap().contains("hostName"));
    assert_eq!(*f.fast_forwarded(), [] as [std::string::String; 0]);
    assert!(!f.spawned());
    assert_eq!(*f.commits().last().unwrap().sha(), before);
    // A value of the wrong type: the second gate.
    f.set_remote_overrides(Some("{ losos.repos.enable = \"yes\"; }".to_string()));
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "refused");
    assert!(out["sync"]["detail"]
        .as_str()
        .unwrap()
        .contains("losos.repos.enable must be true or false"));
    // No overrides.nix at all in the pushed commit.
    f.set_remote_overrides(None);
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "refused");
    assert_eq!(*f.fast_forwarded(), [] as [std::string::String; 0]);
}

/// Only `overrides.nix` is gated, so a pushed commit that changes any
/// other file of `/etc/nixos` (the flake, a module) is not taken at all.
#[test]
fn sync_refuses_a_pushed_commit_that_changes_another_file() {
    let mut f = Doc::sampled(FakeLosos::new().with_config_repo());
    cmd_config_sync(&mut f).unwrap();
    f.remote_commits_mut().push("c".repeat(40));
    f.set_remote_overrides(Some("{ losos.repos.enable = false; }".to_string()));
    f.set_remote_changes(vec![crate::config_repo::ChangedPath::new(
        "flake.nix".to_string(),
        "100644".to_string(),
    )]);
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "refused");
    assert!(out["sync"]["detail"]
        .as_str()
        .unwrap()
        .contains("flake.nix"));
    assert_eq!(*f.fast_forwarded(), [] as [std::string::String; 0]);
    assert!(!f.spawned());
}

#[test]
fn sync_waits_for_a_running_rebuild_before_taking_a_push() {
    let mut f = Doc::sampled(FakeLosos::new().with_config_repo());
    cmd_config_sync(&mut f).unwrap();
    f.remote_commits_mut().push("d".repeat(40));
    f.set_remote_overrides(Some("{ losos.repos.enable = false; }".to_string()));
    f.state_mut()
        .set_rebuild(Some(building("job-9", MSG_STARTED)));
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "waiting");
    assert_eq!(*f.fast_forwarded(), [] as [std::string::String; 0]);
}
