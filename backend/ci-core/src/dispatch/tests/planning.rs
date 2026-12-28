//! What a job is told about its `needs`, and when it is planned.

use super::Fixture;
use crate::dispatch::Round;
use crate::workflow::{Planned, Workflow};
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde_json::{json, Map, Value};

/// `needs.a.result` with rows of `a` in these states.
fn result(states: &[State]) -> Value {
    let jobs: Vec<_> = states.iter().map(|state| ("a", *state)).collect();
    let run = Fixture::new(&["a"], &jobs);
    let (context, failed) = run.run().needs(&["a".into()]).unwrap();
    assert_eq!(failed, context["a"]["result"] != "success");
    context["a"]["result"].clone()
}

#[test]
fn a_matrix_has_one_result() {
    use State::{Cancelled, Error, Failure, Skipped, Success};
    assert_eq!(result(&[Success, Success]), "success");
    assert_eq!(result(&[Success, Skipped]), "success");
    assert_eq!(result(&[Skipped, Skipped]), "skipped");
    assert_eq!(result(&[Success, Cancelled]), "cancelled");
    assert_eq!(result(&[Cancelled, Failure]), "failure");
    assert_eq!(result(&[Error]), "failure");
}

#[test]
fn a_need_that_may_fail_passed() {
    let run = Fixture::new(&["a"], &[("a", State::Failure)]).forgive(0);
    let (context, failed) = run.run().needs(&["a".into()]).unwrap();
    assert_eq!(
        (context["a"]["result"].as_str(), failed),
        (Some("success"), false)
    );
}

#[test]
fn needs_wait_for_every_row_and_the_last_output_wins() {
    let names = ["a".into(), "b".into()];
    let jobs = [("a", State::Success), ("a", State::Success)];
    let run = Fixture::new(&["a", "b"], &jobs);
    assert!(run.run().needs(&names).is_none(), "b has no row yet");
    let run = Fixture::new(&["a"], &[("a", State::Success), ("a", State::Running)]);
    assert!(run.run().needs(&names[..1]).is_none());
    let run = Fixture::new(&["a"], &jobs)
        .output(0, "one", "1")
        .output(0, "both", "1")
        .output(1, "both", "2");
    let (context, _) = run.run().needs(&names[..1]).unwrap();
    assert_eq!(context["a"]["outputs"], json!({ "one": "1", "both": "2" }));
    let none = run.run().needs(&[]).unwrap();
    assert_eq!(none, (Map::new(), false));
}

/// What a round plans for `key` when `build` stands in `state`.
fn plan(key: &str, state: State) -> Option<Result<Option<Vec<Planned>>, String>> {
    let text = "
on: push
jobs:
  build: {runs-on: x, steps: [{run: x}]}
  test: {needs: build, runs-on: x, steps: [{run: x}]}
  mourn: {needs: build, if: failure(), runs-on: x, steps: [{run: x}]}
  broken: {needs: build, runs-on: '${{ (', steps: [{run: x}]}
";
    let workflow = Workflow::from_document("ci.yml", serde_yaml::from_str(text).unwrap()).unwrap();
    let run = Fixture::new(&[], &[("build", state)]);
    Round::build()
        .workflow(&workflow)
        .github(&json!({}))
        .jobs(&run.run())
        .done()
        .plan(key)
}

#[test]
fn a_round_plans_what_its_needs_allow() {
    assert!(plan("build", State::Success).is_none(), "planned already");
    assert!(plan("test", State::Running).is_none(), "still waits");
    let planned = plan("test", State::Success).unwrap().unwrap().unwrap();
    assert_eq!(*planned[0].name(), "test");
    let needs = &planned[0].payload()["contexts"]["needs"];
    assert_eq!(needs["build"]["result"], "success");
    assert_eq!(plan("test", State::Failure).unwrap(), Ok(None), "skipped");
    assert_eq!(plan("mourn", State::Success).unwrap(), Ok(None));
    assert!(plan("mourn", State::Failure).unwrap().unwrap().is_some());
    assert!(plan("broken", State::Success).unwrap().is_err());
}
