//! Every word both ways, and what happens to a word nobody knows.

use std::format;
use std::string::ToString;
use std::vec::Vec;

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
fn no_word_that_is_already_saved_may_change() {
    let words = "\
        unknown queued pending running paused success failure error \
        warning cancelled skipped stopped done failed lost idle building \
        accepted declined ok off synced local waiting diverged refused \
        kept holding unavailable open closed alone inactive active locked \
        worker manager ready down disconnected new allocated assigned \
        preparing starting complete shutdown rejected remove orphaned live \
        seen underpaid confirming paid late repricing \
        sign-in sent cancelling removing";
    let now: Vec<&str> = State::every().map(State::as_str).collect();
    assert_eq!(now, words.split_whitespace().collect::<Vec<_>>());
}

#[test]
fn only_these_are_over() {
    let over = "cancelled complete done error failed failure rejected remove \
        shutdown skipped stopped success";
    let mut now: Vec<&str> = State::every()
        .filter(|state| state.is_over())
        .map(State::as_str)
        .collect();
    now.sort_unstable();
    assert_eq!(now, over.split_whitespace().collect::<Vec<_>>());
}

#[test]
fn a_state_is_one_byte() {
    assert_eq!(size_of::<State>(), 1);
    assert_eq!(size_of::<Option<State>>(), 1);
}
