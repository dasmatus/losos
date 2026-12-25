use losos_t3_core::Answer;

use crate::t3code::refusal::Refusal;

#[test]
fn every_refusal_is_a_sentence_the_shim_can_read() {
    for refusal in [
        Refusal::Unclear,
        Refusal::Full,
        Refusal::NoneConnected,
        Refusal::NoneAnswered,
    ] {
        let line = refusal.answer().line();
        let read = Answer::read(line.as_bytes()).expect("an answer");
        let Answer::Error(words) = read else {
            panic!("{line} is no refusal");
        };
        assert!(words.ends_with('.'), "{words}");
    }
}
