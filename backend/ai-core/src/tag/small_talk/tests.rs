//! Greetings are small talk; anything that asks for something is not.

use super::SmallTalk;

#[test]
fn a_greeting_is_small_talk_in_every_language() {
    for text in [
        "yo",
        "Hi there!",
        "@tag-losos-tag:minty-losos.local yo",
        "hey LosOS, how are you?",
        "Thanks :)",
        "Čau, ako sa máš?",
        "Dobrý deň",
        "Guten Morgen",
        "Hallo, wie geht's?",
    ] {
        assert!(SmallTalk::is(text), "{text}");
    }
}

#[test]
fn a_question_is_not_small_talk() {
    for text in [
        "",
        "@losos",
        "hi, what do I owe?",
        "Write a file about LosOS.",
        "how do I add a printer",
        "ahoj, kde mám faktúry?",
        "Hallo, wie spät ist es?",
    ] {
        assert!(!SmallTalk::is(text), "{text}");
    }
}

#[test]
fn the_prompt_names_the_assistant_and_keeps_its_persona() {
    let prompt = SmallTalk::prompt("Gardener", "Slovak", "Talk like a gardener.");
    assert!(prompt.starts_with("You are Gardener,") && prompt.contains("Reply in Slovak"));
    assert!(prompt.contains("S čím ti môžem pomôcť?"));
    assert!(prompt.ends_with("\nTalk like a gardener."));
    assert!(SmallTalk::prompt("Gardener", "German", " ").ends_with("für dich tun?\""));
}
