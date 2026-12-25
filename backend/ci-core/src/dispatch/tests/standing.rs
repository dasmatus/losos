//! Where a run stands, and `fail-fast`.

use super::Fixture;
use crate::dispatch::Standing;
use losos_states::State;
use serde_json::json;

#[test]
fn a_run_ends_as_its_worst_job_did() {
    let end = |states: [State; 2]| {
        Fixture::new(&["a", "b"], &[("a", states[0]), ("b", states[1])]).standing()
    };
    for (states, want) in [
        ([State::Success, State::Success], State::Success),
        ([State::Success, State::Skipped], State::Success),
        ([State::Skipped, State::Skipped], State::Success),
        ([State::Success, State::Cancelled], State::Cancelled),
        ([State::Failure, State::Cancelled], State::Failure),
        ([State::Cancelled, State::Failure], State::Failure),
        ([State::Error, State::Success], State::Failure),
    ] {
        assert_eq!(end(states), Standing::Ended(want), "{states:?}");
    }
}

#[test]
fn a_job_that_may_fail_does_not_fail_its_run() {
    let jobs = [("a", State::Failure), ("b", State::Success)];
    let run = Fixture::new(&["a", "b"], &jobs).forgive(0);
    assert_eq!(run.standing(), Standing::Ended(State::Success));
    let jobs = [("a", State::Error), ("b", State::Cancelled)];
    let run = Fixture::new(&["a", "b"], &jobs).forgive(0);
    assert_eq!(run.standing(), Standing::Ended(State::Cancelled));
}

#[test]
fn a_run_goes_on_until_every_job_is_over() {
    let run = Fixture::new(&["a", "b"], &[("a", State::Failure), ("b", State::Queued)]);
    assert_eq!(run.standing(), Standing::Unchanged);
    let run = Fixture::new(&["a", "b"], &[("a", State::Running)]);
    assert_eq!(run.standing(), Standing::Unchanged);
    assert_eq!(run.run().standing(State::Queued), Standing::Started);
    let run = Fixture::new(&["a"], &[("a", State::Queued)]);
    assert_eq!(run.run().standing(State::Queued), Standing::Unchanged);
}

#[test]
fn a_run_whose_next_job_never_comes_is_stuck() {
    let run = Fixture::new(&["a", "b"], &[("a", State::Success)]);
    assert_eq!(run.standing(), Standing::Stuck);
    // With no job at all there is nothing to go by yet.
    let run = Fixture::new(&["a"], &[]);
    assert_eq!(run.standing(), Standing::Unchanged);
}

/// A matrix of `a` with one failed combination, and `b` beside it.
fn matrix() -> Fixture {
    Fixture::new(
        &["b", "a"],
        &[
            ("a", State::Failure),
            ("a", State::Running),
            ("b", State::Running),
            ("a", State::Success),
            ("a", State::Queued),
        ],
    )
}

#[test]
fn a_failed_combination_ends_the_rest_of_its_matrix() {
    assert_eq!(matrix().run().fail_fast(), [1, 4]);
    assert_eq!(matrix().fail_fast(&json!(true)).run().fail_fast(), [1, 4]);
}

#[test]
fn fail_fast_leaves_what_it_should() {
    let none: [i64; 0] = [];
    assert_eq!(matrix().fail_fast(&json!(false)).run().fail_fast(), none);
    assert_eq!(matrix().forgive(0).run().fail_fast(), none);
    let alone = Fixture::new(&["a", "b"], &[("a", State::Failure), ("b", State::Queued)]);
    assert_eq!(alone.run().fail_fast(), none);
    let cancelled = Fixture::new(&["a"], &[("a", State::Cancelled), ("a", State::Queued)]);
    assert_eq!(cancelled.run().fail_fast(), none);
}
