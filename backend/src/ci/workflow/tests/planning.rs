//! Tests of planning: desktop jobs, needs and if, the archive.

use super::*;

#[test]
fn desktop_jobs_take_only_fixed_steps_filled_in() {
    let wf = |steps: &str, runs_on: &str| {
        parse(
            "f.yml",
            &format!("on: push\njobs:\n  a:\n    runs-on: {runs_on}\n    steps: {steps}\n"),
        )
        .unwrap()
    };
    let github = json!({ "actor": "ada" });
    let plan = |w: &Workflow| plan_job(w, "a", &github, &Map::new(), false, false);

    let ok = wf(
        "[{uses: losos/desktop-lock, with: {user: '${{ github.actor }}'}, name: Lock}]",
        "[losos-desktop, reception]",
    );
    let planned = plan(&ok).unwrap().unwrap();
    assert_eq!(planned[0].desktop.as_deref(), Some("reception"));
    assert!(!planned[0].self_hosted);
    assert_eq!(
        planned[0].payload["steps"],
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
        let e = plan(&wf(steps, runs_on)).unwrap_err();
        assert!(e.contains(why), "{steps} on {runs_on}: {e}");
    }
}

#[test]
fn planning_follows_needs_and_if() {
    let wf = parse("ci.yml", CI).unwrap();
    let ev = push("refs/heads/main");
    let run = RunInfo {
        owner: "matus",
        repo: "site",
        run_id: 3,
        run_number: 1,
        workflow: &wf,
        event: &ev,
        server_url: "https://mattbox.local/git",
    };
    let gh = github_context(&run);
    assert_eq!(gh["ref_name"], "main");
    let build = plan_job(&wf, "build", &gh, &Map::new(), false, false)
        .unwrap()
        .unwrap();
    assert_eq!(build.len(), 1);
    assert_eq!(build[0].name, "build");
    assert_eq!(build[0].payload["env"]["GREETING"], "hello");

    let needs = json!({ "build": { "result": "success", "outputs": { "version": "1.2" } } });
    let test = plan_job(&wf, "test", &gh, needs.as_object().unwrap(), false, false)
        .unwrap()
        .unwrap();
    assert_eq!(test.len(), 4);
    assert_eq!(test[0].name, "test (ubuntu-latest, 18)");
    assert!(test[2].self_hosted);
    assert_eq!(test[2].payload["runsOn"], json!(["self-hosted"]));
    assert_eq!(test[3].payload["runsOn"], json!(["windows-latest"]));

    // A failed need skips a job without a status check in its if.
    assert!(
        plan_job(&wf, "deploy", &gh, needs.as_object().unwrap(), true, false)
            .unwrap()
            .is_none()
    );
    let other = push("refs/heads/release/2");
    let gh2 = github_context(&RunInfo {
        event: &other,
        ..run
    });
    assert!(plan_job(
        &wf,
        "deploy",
        &gh2,
        needs.as_object().unwrap(),
        false,
        false
    )
    .unwrap()
    .is_none());
    assert!(
        plan_job(&wf, "deploy", &gh, needs.as_object().unwrap(), false, false)
            .unwrap()
            .is_some()
    );
}

#[test]
fn workflows_come_out_of_the_archive() {
    use std::io::Write;
    let mut tar = tar::Builder::new(Vec::new());
    for (path, body) in [
        (".github/workflows/ci.yml", "on: push"),
        (".github/workflows/sub/x.yml", "nope"),
        ("README.md", "hi"),
    ] {
        let mut h = tar::Header::new_gnu();
        h.set_size(body.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tar.append_data(&mut h, path, body.as_bytes()).unwrap();
    }
    let raw = tar.into_inner().unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&raw).unwrap();
    let files = files_in_archive(&gz.finish().unwrap()).unwrap();
    assert_eq!(
        files,
        vec![(
            ".github/workflows/ci.yml".to_string(),
            "on: push".to_string()
        )]
    );
}
