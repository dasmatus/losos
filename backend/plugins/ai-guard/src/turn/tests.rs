use super::{Step, Turn};
use crate::{Budget, Chunk, Mode};
use alloc::{format, vec::Vec};

fn thought(text: &str) -> Chunk {
    Chunk {
        thinking: text.into(),
        ..Chunk::default()
    }
}

fn said(text: &str, done: bool) -> Chunk {
    Chunk {
        text: text.into(),
        done,
        ..Chunk::default()
    }
}

#[test]
fn reasons_then_answers() {
    let mut turn = Turn::new(Mode::Thinking);
    assert_eq!(
        turn.take(&thought("The note asks about watering. ")),
        Step::More
    );
    assert!(turn.thinking());
    assert_eq!(
        turn.take(&said("Water them every morning.", false)),
        Step::More
    );
    assert!(!turn.thinking());
    assert_eq!(turn.take(&said(" ", true)), Step::Done);
    assert_eq!(turn.answer(), "Water them every morning.");
    assert!(!turn.repeated());
}

#[test]
fn reasoning_that_loops_is_asked_again_plainly() {
    let mut turn = Turn::new(Mode::Thinking);
    let mut step = Step::More;
    for _ in 0..4 {
        step = turn.take(&thought("I should answer the question briefly now. "));
    }
    assert_eq!(step, Step::Again);
}

#[test]
fn reasoning_past_its_budget_is_asked_again_plainly() {
    let mut turn = Turn::new(Mode::Thinking);
    let mut steps = Vec::new();
    for index in 0..Budget::Thinking.tokens() {
        steps.push(turn.take(&thought(&format!("w{index} "))));
    }
    assert_eq!(steps.last(), Some(&Step::Again));
    assert!(steps[..steps.len() - 1]
        .iter()
        .all(|step| *step == Step::More));
}

#[test]
fn reasoning_with_no_answer_is_asked_again_but_plain_ends() {
    let mut turn = Turn::new(Mode::Thinking);
    turn.take(&thought("Hm."));
    assert_eq!(turn.take(&said("", true)), Step::Again);
    let mut plain = Turn::new(Mode::Plain);
    assert_eq!(plain.take(&said("", true)), Step::Done);
    assert_eq!(plain.answer(), "");
}

#[test]
fn an_answer_that_repeats_is_cut_and_marked() {
    let mut turn = Turn::new(Mode::Plain);
    let words = "I'm ready to answer your questions with a few sentences. ";
    assert_eq!(turn.take(&said("Okay, I'm ready. ", false)), Step::More);
    assert_eq!(turn.take(&said(words, false)), Step::More);
    assert_eq!(turn.take(&said(words, false)), Step::Done);
    assert_eq!(
        turn.answer(),
        "Okay, I'm ready. I'm ready to answer your questions with a few sentences."
    );
    assert!(turn.repeated());
}

#[test]
fn reasoning_is_tried_only_where_it_is_on() {
    assert_eq!(Mode::order(true), &[Mode::Thinking, Mode::Plain]);
    assert_eq!(Mode::order(false), &[Mode::Plain]);
}
