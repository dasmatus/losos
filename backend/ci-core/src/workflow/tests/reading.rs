//! Tests of reading a workflow and of what starts it.

use super::Fixture;

#[test]
fn triggers_and_filters() {
    let wf = Fixture::parse(".github/workflows/ci.yml", Fixture::ci()).unwrap();
    assert_eq!(wf.name, "CI");
    assert_eq!(wf.jobs, ["build", "test", "deploy"]);
    assert!(wf.started_by(&Fixture::push("refs/heads/main")));
    assert!(wf.started_by(&Fixture::push("refs/heads/release/1.0")));
    assert!(!wf.started_by(&Fixture::push("refs/heads/dev")));
    assert!(!wf.started_by(&Fixture::push("refs/tags/v1")));
    assert!(wf.dispatchable());

    let tags = Fixture::parse(
        "t.yml",
        "on:\n  push:\n    tags: ['v*']\njobs:\n  a:\n    runs-on: x\n    steps: [{run: x}]\n",
    )
    .unwrap();
    assert!(tags.started_by(&Fixture::push("refs/tags/v1.0")));
    assert!(!tags.started_by(&Fixture::push("refs/heads/main")));
    let plain = Fixture::parse(
        "p.yml",
        "on: [push]\njobs:\n  a:\n    runs-on: x\n    steps: [{run: x}]\n",
    )
    .unwrap();
    assert!(plain.started_by(&Fixture::push("refs/heads/anything")));
    assert!(plain.started_by(&Fixture::push("refs/tags/v1")));
}

#[test]
fn broken_workflows_say_why() {
    let err = Fixture::parse(
        "a.yml",
        "on: push\njobs:\n  a:\n    needs: b\n    runs-on: x\n    steps: [{run: x}]\n",
    )
    .unwrap_err();
    assert!(err.contains("needs b"), "{err}");
    let err = Fixture::parse("a.yml", "on: push\njobs:\n  a:\n    needs: b\n    runs-on: x\n    steps: [{run: x}]\n  b:\n    needs: a\n    runs-on: x\n    steps: [{run: x}]\n").unwrap_err();
    assert!(err.contains("circle"), "{err}");
    let err = Fixture::parse(
        "a.yml",
        "on: push\njobs:\n  a:\n    uses: o/r/.github/workflows/x.yml@v1\n",
    )
    .unwrap_err();
    assert!(err.contains("reusable"), "{err}");
}
