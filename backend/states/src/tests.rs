//! Every word both ways, and what happens to a word nobody knows.

use std::format;
use std::string::ToString;

use crate::State;

#[test]
fn every_word_reads_back_as_itself() {
    for state in State::every() {
        assert_eq!(State::read(state.as_str()), state);
        assert_eq!(state.to_string(), state.as_str());
        let json = format!("\"{}\"", state.as_str());
        assert_eq!(serde_json::to_string(&state).unwrap(), json);
        assert_eq!(serde_json::from_str::<State>(&json).unwrap(), state);
    }
}

#[test]
fn a_word_nobody_knows_still_reads() {
    assert_eq!(State::read("hibernating"), State::Unknown);
    assert_eq!(State::read(""), State::Unknown);
    assert_eq!(State::read("Running"), State::Unknown);
    let read: State = serde_json::from_str("\"hibern\\u0061ting\"").unwrap();
    assert_eq!(read, State::Unknown);
    assert!(serde_json::from_str::<State>("7").is_err());
}

#[test]
fn an_app_takes_only_its_own_words() {
    let ends = [State::Success, State::Failure];
    assert_eq!(State::among("success", &ends), Some(State::Success));
    assert_eq!(State::among("accepted", &ends), None);
    assert_eq!(State::among("hibernating", &ends), None);
}

#[test]
fn a_task_out_of_reach_is_not_over() {
    assert!(State::Skipped.is_over());
    assert!(!State::Queued.is_over());
    assert!(!State::Orphaned.is_over());
    assert!(!State::Unknown.is_over());
}

#[test]
fn a_state_is_one_byte() {
    assert_eq!(size_of::<State>(), 1);
    assert_eq!(size_of::<Option<State>>(), 1);
}
