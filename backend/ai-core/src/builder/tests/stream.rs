//! The model's answer as it comes.

use alloc::format;

use super::Given;
use crate::builder::{Heard, Limit, Reading, Tokens};

#[test]
fn an_answer_going_round_in_circles_is_seen() {
    let lines = "<span></span>\n".repeat(Limit::LoopLines.value());
    assert!(Reading::looped(&format!("```html\n{lines}")));
    assert!(!Reading::looped(
        &"<span></span>\n".repeat(Limit::LoopLines.value() - 1)
    ));
    assert!(!Reading::looped("a\n}\n}\n}\nb\n}\n}\n"));
    assert!(!Reading::looped(""));
}

#[test]
fn a_whole_answer_is_its_pieces_and_what_it_took() {
    let mut reading = Reading::default();
    assert_eq!(reading.take("  "), Heard::default());
    assert!(reading.take(&Given::piece("```html\n")).wrote);
    assert!(reading.take(&Given::piece("<p>")).wrote);
    assert_eq!(reading.lines(), 2);
    assert!(!reading.settled());
    let end = r#"{"message":{"content":""},"done":true,"done_reason":"length","prompt_eval_count":7,"eval_count":3}"#;
    assert_eq!(
        reading.take(end),
        Heard {
            wrote: true,
            cut: false,
            finished: Some(Tokens {
                prompt: Some(7),
                answer: Some(3)
            }),
        }
    );
    assert!(reading.settled());
    let answer = reading.finish().unwrap();
    assert_eq!(answer.text, "```html\n<p>");
    assert!(answer.at_limit && !answer.looped);
}

#[test]
fn an_answer_that_repeats_itself_is_cut_off_there() {
    let mut reading = Reading::default();
    let line = Given::piece("<i></i>\n");
    for _ in 1..Limit::LoopLines.value() {
        assert!(!reading.take(&line).cut);
    }
    assert!(reading.take(&line).cut);
    assert!(reading.settled());
    assert!(reading.finish().unwrap().looped);
}

#[test]
fn an_answer_that_fails_or_stops_short_says_why() {
    let mut refused = Reading::default();
    refused.take(r#"{"error":"model requires more system memory"}"#);
    assert_eq!(
        refused.finish().unwrap_err(),
        "ollama: model requires more system memory"
    );
    let mut garbled = Reading::default();
    garbled.take("<html>");
    assert_eq!(garbled.finish().unwrap_err(), "ollama: not a chunk: <html>");
    let mut short = Reading::default();
    short.take(&Given::piece("half"));
    assert_eq!(
        short.finish().unwrap_err(),
        "the answer ended before the model said it was done"
    );
}
