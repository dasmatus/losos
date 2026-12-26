//! Tests of runs on the mesh and at home: needs, matrices, cancelling.

use super::*;

#[test]
fn a_push_runs_on_the_mesh_and_needs_carry_outputs() {
    let (ci, mesh, _forge, dir) = setup(true);
    let runs = ci.on_event(&push()).unwrap();
    assert_eq!(runs.len(), 1);
    let run = runs[0];
    // build goes to the mesh, local stays on this box, test waits.
    assert_eq!(mesh.names(), ["CI / build"]);
    let jobs = ci.store.jobs(run).unwrap();
    assert_eq!(jobs.len(), 2);
    let local = jobs.iter().find(|j| j.job_key == "local").unwrap();
    assert_eq!(local.placement, "box");

    let mut outs = Map::new();
    outs.insert("version".into(), json!("1.2"));
    mesh.finish("build", State::Success, Some(&outs));
    ci.tick().unwrap();
    // The matrix is planned with the build's output.
    assert_eq!(mesh.names().len(), 3);
    let test = ci
        .store
        .jobs(run)
        .unwrap()
        .into_iter()
        .find(|j| j.name == "test (1)")
        .unwrap();
    assert_eq!(
        test.payload
            .pointer("/contexts/needs/build/outputs/version"),
        Some(&json!("1.2"))
    );

    // This box's runner takes the self-hosted job and passes it.
    let work = ci.claim(0).unwrap().unwrap();
    assert_eq!(work.kind, "box");
    assert_ne!(work.archive, [] as [u8; 0]);
    let stop = ci
        .report(
            "box",
            &work.id,
            &Report {
                log: "here\n".into(),
                state: Some(State::Success),
                exit_code: Some(0),
                outputs: None,
            },
        )
        .unwrap();
    assert!(!stop);
    mesh.finish("test", State::Success, None);
    ci.tick().unwrap();
    let run = ci.store.run(run).unwrap().unwrap();
    assert_eq!(run.state, State::Success);
    assert!(ci.read_log(local.id, 0).contains("here"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn fail_fast_cancels_the_rest_of_the_matrix() {
    let (ci, mesh, _forge, dir) = setup(true);
    let run = ci.on_event(&push()).unwrap()[0];
    mesh.finish("build", State::Success, None);
    ci.tick().unwrap();
    mesh.finish("test (1)", State::Failure, None);
    ci.tick().unwrap();
    let jobs = ci.store.jobs(run).unwrap();
    let two = jobs.iter().find(|j| j.name == "test (2)").unwrap();
    assert_eq!(two.state, State::Cancelled);
    let work = ci.claim(0).unwrap().unwrap();
    ci.report(
        "box",
        &work.id,
        &Report {
            state: Some(State::Success),
            ..Report::default()
        },
    )
    .unwrap();
    assert_eq!(ci.store.run(run).unwrap().unwrap().state, State::Failure);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn without_an_edge_everything_stays_home() {
    let (ci, mesh, _forge, dir) = setup(false);
    let run = ci.on_event(&push()).unwrap()[0];
    assert_eq!(mesh.names(), [] as [std::string::String; 0]);
    assert!(ci
        .store
        .jobs(run)
        .unwrap()
        .iter()
        .all(|j| j.placement == "box"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn cancelling_stops_running_box_jobs() {
    let (ci, _mesh, _forge, dir) = setup(false);
    let run = ci.on_event(&push()).unwrap()[0];
    let work = ci.claim(0).unwrap().unwrap();
    ci.cancel_run(run, "matus").unwrap();
    assert!(ci.report("box", &work.id, &Report::default()).unwrap());
    assert_eq!(ci.store.run(run).unwrap().unwrap().state, State::Cancelled);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_broken_workflow_is_a_run_that_never_started() {
    let (mut ci, _mesh, _forge, dir) = setup(false);
    let forge = Arc::new(FakeForge {
        archive: archive(&[(".github/workflows/bad.yml", "on: push\njobs: {}\n")]),
    });
    ci.forge = Box::new(forge.clone());
    let run = ci.on_event(&push()).unwrap()[0];
    let run = ci.store.run(run).unwrap().unwrap();
    assert_eq!(run.state, State::Error);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_pull_request_run_from_before_the_upgrade_is_cancelled() {
    let (ci, _mesh, _forge, dir) = setup(true);
    let event = json!({ "kind": "pull_request", "number": 3, "headSha": "b".repeat(40) });
    let run = ci
        .store
        .create_run(
            &NewRun {
                owner: "matus",
                repo: "site",
                private: false,
                workflow_file: ".github/workflows/ci.yml",
                workflow_name: "ci",
                workflow_text: WF,
                event: "pull_request",
                event_json: &event.to_string(),
                sha: &"b".repeat(40),
                git_ref: "refs/pull/3/head",
                title: "old",
                actor: "eva",
            },
            State::Queued,
            "",
        )
        .unwrap();
    ci.advance(run).unwrap();
    let saved = ci.store.run(run).unwrap().unwrap();
    assert_eq!(saved.state, State::Cancelled);
    assert!(saved.message.contains("LosOS Repos checks pull requests"));
    let again = ci.rerun(run, "matus").unwrap_err().to_string();
    assert!(again.contains("pull request"), "{again}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn events_and_windows() {
    let ev = json!({
        "kind": "push", "owner": "matus", "repo": "site", "private": true,
        "ref": "refs/tags/v1", "before": "0".repeat(40), "after": "b".repeat(40),
        "pusher": "eva",
    });
    let inc = parse_event(&ev).unwrap();
    assert!(inc.private);
    assert_eq!(inc.event.git_ref(), "refs/tags/v1");
    assert_eq!(event_from_json(&event_to_json(&inc.event)), Some(inc.event));
    let pr = json!({
        "kind": "pull_request", "action": "opened", "owner": "matus", "repo": "site",
        "number": 3, "headSha": "b".repeat(40),
    });
    assert!(
        parse_event(&pr).is_none(),
        "checks are speedrun's, not Mesh CI's"
    );
    let deleted = json!({ "kind": "push", "owner": "a", "repo": "b", "after": "0".repeat(40) });
    assert!(parse_event(&deleted).is_none());
    assert!(in_window("23:00", "07:00", 23 * 60 + 30));
    assert!(in_window("23:00", "07:00", 60));
    assert!(!in_window("23:00", "07:00", 12 * 60));
    assert!(in_window("09:00", "17:00", 9 * 60));
    assert!(!in_window("09:00", "17:00", 17 * 60));
}
