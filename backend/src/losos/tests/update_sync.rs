use super::*;

#[test]
fn update_follows_when_a_commit_has_no_known_time() {
    // A box whose mark the repository no longer holds follows as before.
    let mut f = following();
    f.upstream_head = Some("a".repeat(40));
    cmd_config_update(&mut f).unwrap();
    f.upstream_bases.insert("b".repeat(40), 1);
    f.upstream_head = Some("b".repeat(40));
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "ok");
    assert_eq!(f.upstream_mark.as_ref().unwrap().upstream, "b".repeat(40));
}

#[test]
fn update_commits_a_pending_change_before_it_looks() {
    let mut f = following();
    f.upstream_head = Some("a".repeat(40));
    f.set_quirk(crate::fake::Quirk::Dirty, true);
    cmd_config_update(&mut f).unwrap();
    let subjects: Vec<_> = f.commits.iter().map(|c| c.subject.as_str()).collect();
    assert_eq!(
        subjects[subjects.len() - 2..],
        [
            "Uncommitted changes",
            "Update to dasmatus/losos main aaaaaaaaaa"
        ]
    );
}

#[test]
fn update_keeps_files_someone_changed_and_says_so() {
    let mut f = following();
    f.upstream_head = Some("a".repeat(40));
    f.set_quirk(crate::fake::Quirk::EditedOutside, true);
    let commits = f.commits.len();
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "kept");
    assert_eq!(f.commits.len(), commits);
    assert!(f.upstream_mark.is_none());
}

#[test]
fn update_waits_for_a_rebuild_and_survives_no_network() {
    let mut f = following();
    f.upstream_head = Some("a".repeat(40));
    f.state.rebuild = Some(building("job-9", MSG_STARTED));
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "waiting");
    assert!(f.upstream_mark.is_none());

    let mut f = following();
    let commits = f.commits.len();
    let out = cmd_config_update(&mut f).unwrap();
    assert_eq!(out["upstream"]["report"]["state"], "unavailable");
    assert_eq!(f.commits.len(), commits);
    assert!(f.upstream_report.is_some(), "the report is kept");
}

#[test]
fn sync_reports_diverged_and_touches_neither_side() {
    let mut f = FakeLosos::new().with_config_repo();
    cmd_config_sync(&mut f).unwrap();
    cmd_apply(&mut f, "{ losos.hostName = \"box2\"; }").unwrap();
    f.remote_commits.push("c".repeat(40));
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "diverged");
    assert_eq!(f.pushed.len(), 1, "no force-push");
    assert_eq!(f.fast_forwarded, [] as [std::string::String; 0]);
    assert_eq!(f.remote_commits.len(), 2);
}

#[test]
fn sync_reports_unavailable_while_losos_repos_is_not_up() {
    // No routes at all: the pod is still starting.
    let mut f = FakeLosos::new();
    f.repo = FakeLosos::new().with_config_repo().repo;
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "unavailable");
    assert_eq!(f.pushed, [] as [std::string::String; 0]);
    // The API answers but the remote does not.
    let mut f = FakeLosos::new().with_config_repo();
    f.set_quirk(crate::fake::Quirk::FetchFails, true);
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "unavailable");
    assert_eq!(f.pushed, [] as [std::string::String; 0]);
    assert!(f.sync_report.is_some(), "the report is kept for the pane");
}

#[test]
fn sync_makes_sure_of_the_owner_and_the_repository_first() {
    let mut f = FakeLosos::new().with_config_repo();
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    let calls: Vec<&str> = f.git_calls.iter().map(String::as_str).collect();
    assert_eq!(
        calls,
        vec![
            "PUT /api/v1/admin/users/notshared",
            "PUT /api/v1/admin/users/notshared/repos/losos-config",
        ]
    );
    assert_eq!(f.pushed.len(), 1);
    // Both calls are "ensure": a repeat asks again and makes nothing twice.
    f.git_routes.insert(
        "PUT /api/v1/admin/users/notshared/repos/losos-config".into(),
        (
            409,
            r#"{"message":"There is already a repository."}"#.into(),
        ),
    );
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok");
}

#[test]
fn a_refusal_from_losos_repos_is_reported_not_raised() {
    let mut f = FakeLosos::new().with_config_repo();
    f.git_routes.insert(
        "PUT /api/v1/admin/users/notshared".into(),
        (
            403,
            r#"{"message":"Only the box's administrator may do this."}"#.into(),
        ),
    );
    let out = cmd_config_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "error");
    assert!(out["sync"]["detail"]
        .as_str()
        .unwrap()
        .contains("administrator"));
}

#[test]
fn t3_code_without_an_edge_is_refused_and_nothing_is_written() {
    let on = "{\n  losos.t3code.enable = true;\n}\n";
    let mut fake = FakeLosos::new();
    fake.edge = crate::edge::Edgeless::status();
    let before = fake.config.clone();
    let refused = cmd_apply(&mut fake, on).unwrap_err();
    assert!(refused
        .downcast_ref::<crate::edge::EdgeOnlyRefused>()
        .is_some());
    assert_eq!(fake.config, before);
    assert!(gate_overrides(&mut fake, on)
        .unwrap_err()
        .contains("T3 Code"));
    fake.edge.reachable = true;
    cmd_apply(&mut fake, on).unwrap();
}
