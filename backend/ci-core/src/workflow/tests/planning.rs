//! Tests of planning: desktop jobs, needs and if.

use super::Fixture;
use crate::workflow::{RunInfo, Workflow};
use alloc::format;
use serde_json::{json, Map};

#[test]
fn desktop_jobs_take_only_fixed_steps_filled_in() {
    let wf = |steps: &str, runs_on: &str| {
        Fixture::parse(
            "f.yml",
            &format!("on: push\njobs:\n  a:\n    runs-on: {runs_on}\n    steps: {steps}\n"),
        )
        .unwrap()
    };
    let github = json!({ "actor": "ada" });
    let plan = |flow: &Workflow| flow.plan_job("a", &github, &Map::new(), false, false);

    let ok = wf(
        "[{uses: losos/desktop-lock, with: {user: '${{ github.actor }}'}, name: Lock}]",
        "[losos-desktop, reception]",
    );
    let planned = plan(&ok).unwrap().unwrap();
    assert_eq!(planned[0].desktop().as_deref(), Some("reception"));
    assert!(!planned[0].self_hosted());
    assert_eq!(
        planned[0].payload()["steps"],
        json!([{ "uses": "losos/desktop-lock", "with": { "user": "ada" }, "name": "Lock" }])
    );

    for (steps, runs_on, why) in [
        ("[{run: id}]", "[losos-desktop, reception]", "not run"),
        (
            "[{uses: actions/checkout@v4}]",
            "[losos-desktop, reception]",
            "uses one of",
        ),
        (
            "[{uses: losos/desktop-update}]",
            "[losos-desktop]",
            "one joined computer",
        ),
        (
            "[{uses: losos/desktop-update}]",
            "[losos-desktop, a, b]",
            "one joined computer",
        ),
        (
            "[{uses: losos/desktop-lock}]",
            "[losos-desktop, r]",
            "needs with.user",
        ),
        (
            "[{uses: losos/desktop-update, with: {x: y}}]",
            "[losos-desktop, r]",
            "takes no x",
        ),
        (
            "[{uses: losos/desktop-lock, with: {user: 'a b'}}]",
            "[losos-desktop, r]",
            "letters",
        ),
        (
            "[{uses: losos/desktop-update, env: {A: b}}]",
            "[losos-desktop, r]",
            "not env",
        ),
        ("[]", "[losos-desktop, r]", "needs steps"),
    ] {
        let err = plan(&wf(steps, runs_on)).unwrap_err();
        assert!(err.contains(why), "{steps} on {runs_on}: {err}");
    }
}

#[test]
fn planning_follows_needs_and_if() {
    let wf = Fixture::parse("ci.yml", Fixture::ci()).unwrap();
    let ev = Fixture::push("refs/heads/main");
    let run = RunInfo::build()
        .owner("matus")
        .repo("site")
        .run_id(3)
        .run_number(1)
        .workflow(&wf)
        .event(&ev)
        .server_url("https://mattbox.local/git")
        .done();
    let gh = run.github_context();
    assert_eq!(gh["ref_name"], "main");
    let build = wf
        .plan_job("build", &gh, &Map::new(), false, false)
        .unwrap()
        .unwrap();
    assert_eq!(build.len(), 1);
    assert_eq!(*build[0].name(), "build");
    assert_eq!(build[0].payload()["env"]["GREETING"], "hello");

    let needs = json!({ "build": { "result": "success", "outputs": { "version": "1.2" } } });
    let test = wf
        .plan_job("test", &gh, needs.as_object().unwrap(), false, false)
        .unwrap()
        .unwrap();
    assert_eq!(test.len(), 4);
    assert_eq!(*test[0].name(), "test (ubuntu-latest, 18)");
    assert!(test[2].self_hosted());
    assert_eq!(test[2].payload()["runsOn"], json!(["self-hosted"]));
    assert_eq!(test[3].payload()["runsOn"], json!(["windows-latest"]));

    // A failed need skips a job without a status check in its if.
    assert!(wf
        .plan_job("deploy", &gh, needs.as_object().unwrap(), true, false)
        .unwrap()
        .is_none());
    let other = Fixture::push("refs/heads/release/2");
    let gh2 = run.with_event(&other).github_context();
    assert!(wf
        .plan_job("deploy", &gh2, needs.as_object().unwrap(), false, false)
        .unwrap()
        .is_none());
    assert!(wf
        .plan_job("deploy", &gh, needs.as_object().unwrap(), false, false)
        .unwrap()
        .is_some());
}

#[test]
fn timeouts_are_whole_minutes_from_one_to_six_hours() {
    for (given, minutes) in [
        ("5.9", 5),
        ("0", 1),
        ("-3", 1),
        ("1000", 360),
        ("soon", 360),
        ("${{ 2 }}", 2),
    ] {
        let text = format!(
            "on: push\njobs:\n  a:\n    runs-on: x\n    timeout-minutes: {given}\n    steps: [{{run: x}}]\n"
        );
        let planned = Fixture::parse("t.yml", &text)
            .unwrap()
            .plan_job("a", &json!({}), &Map::new(), false, false)
            .unwrap()
            .unwrap();
        assert_eq!(planned[0].timeout_minutes(), minutes, "{given}");
    }
}
