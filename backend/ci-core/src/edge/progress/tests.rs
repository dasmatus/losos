use super::{EdgeJob, Map, Report, State};
use serde_json::json;

fn edge_job(state: &str) -> EdgeJob {
    serde_json::from_value(json!({ "id": "e1", "state": state, "runner": "box-2" })).unwrap()
}

#[test]
fn the_edge_s_word_becomes_a_state_of_the_row() {
    for state in [
        State::Queued,
        State::Running,
        State::Success,
        State::Failure,
        State::Error,
        State::Cancelled,
    ] {
        assert_eq!(edge_job(state.as_str()).job_state(), Some(state));
    }
    assert_eq!(edge_job("lost").job_state(), Some(State::Error));
    // Words that are states elsewhere, and one that is none.
    for word in ["skipped", "paused", "teleported"] {
        assert_eq!(edge_job(word).job_state(), None, "{word}");
    }
}

#[test]
fn a_job_moves_only_when_the_edge_names_a_runner() {
    let mut job = edge_job("running");
    assert!(job.moved_from(""));
    assert!(!job.moved_from("box-2"));
    job.runner = None;
    assert!(!job.moved_from("box-3"));
}

#[test]
fn a_report_ends_a_job_with_a_word_it_knows_or_an_error() {
    let ended = |word: &str| {
        let report: Report = serde_json::from_value(json!({ "state": word })).unwrap();
        report.ended()
    };
    assert_eq!(ended("cancelled"), Some(State::Cancelled));
    assert_eq!(ended("hibernating"), Some(State::Error));
    assert_eq!(ended("running"), Some(State::Error));
    assert_eq!(Report::default().ended(), None);
}

#[test]
fn only_the_last_report_says_how_it_ended() {
    let piece = Report::piece("a".into());
    assert_eq!((piece.ended(), piece.exit_code), (None, None));
    let outputs = Map::new();
    let last = |state| Report::last("b".into(), state, &outputs);
    assert_eq!(last(State::Success).exit_code, Some(0));
    assert_eq!(last(State::Cancelled).exit_code, Some(1));
    assert_eq!(last(State::Failure).outputs, Some(Map::new()));
}
