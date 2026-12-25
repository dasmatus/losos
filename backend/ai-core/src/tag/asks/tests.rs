use super::super::fixtures::Garden;
use super::*;
use alloc::vec;

fn with_asks(states: &[Progress]) -> State {
    let mut state = State::seeded();
    for (seed, word) in (0..).zip(states) {
        let mut job = Garden::ask(seed, "tag-losos-tag", "hi");
        job.set_state(*word);
        state.jobs_mut().push(job);
    }
    state
}

#[test]
fn a_full_file_lets_the_oldest_go() {
    let mut state = State::seeded();
    for seed in 0..=128 {
        let job = Garden::ask(seed, "tag-losos-tag", "hi");
        state.enqueue(job, String::new).unwrap();
    }
    assert_eq!(state.jobs().len(), Limit::Jobs.count());
    assert_eq!(*state.jobs()[0].id(), *Garden::stamp(1).id());
    let again = Garden::ask(128, "tag-losos-tag", "hi");
    assert_eq!(
        state.enqueue(again, String::new),
        Err("already queued".into())
    );
    let named = Garden::ask(0, "tag-losos-tag", "hi").with_id("../etc".into());
    let kept = state.enqueue(named, || "f".repeat(24)).unwrap();
    assert_eq!(kept.id(), &"f".repeat(24));
}

#[test]
fn a_paused_suggestion_and_a_running_mention() {
    let mut state = with_asks(&[Progress::Running, Progress::Queued, Progress::Done]);
    let changed = Asks(state.jobs_mut()).pause(true);
    assert_eq!(changed, vec![Garden::stamp(1).into_id()]);
    assert_eq!(state.jobs()[1].state(), Progress::Paused);
    assert_eq!(state.next_ask(true), None);
    assert_eq!(state.next_ask(false), Some(&state.jobs()[1]));
    assert_eq!(Asks(state.jobs_mut()).pause(false).len(), 1);
    assert_eq!(state.jobs()[1].state(), Progress::Queued);
    assert_eq!(state.jobs()[0].state(), Progress::Running);
    assert!(state.next_ask(true).is_some());
    state.jobs_mut()[1].set_origin(Origin::Suggestion);
    assert_eq!(state.next_ask(true), None);
}

#[test]
fn a_person_stops_only_their_own_ask() {
    let mut state = with_asks(&[Progress::Running]);
    let id = state.jobs()[0].id().clone();
    assert!(state.stop(Some("jan"), false, &id).is_err());
    assert!(state.stop(None, false, &id).is_err());
    assert!(!state.is_stopped(&id));
    state.stop(Some("eva"), false, &id).unwrap();
    assert!(state.is_stopped(&id));
    assert_eq!(state.stop(None, true, "x"), Err("no such ask: x".into()));
}

#[test]
fn a_turn_ends_done_or_failed() {
    let mut state = with_asks(&[Progress::Running, Progress::Running]);
    let long = "é".repeat(Limit::AnswerChars.count() + 5);
    Asks(state.jobs_mut()).finish(Garden::stamp(0).id(), &long, None);
    Asks(state.jobs_mut()).finish(Garden::stamp(1).id(), "", Some("no model"));
    assert_eq!(state.jobs()[0].state(), Progress::Done);
    assert_eq!(
        state.jobs()[0].answer().chars().count(),
        Limit::AnswerChars.count()
    );
    assert_eq!(state.jobs()[1].state(), Progress::Failed);
    assert_eq!(state.jobs()[1].error().as_deref(), Some("no model"));
}
