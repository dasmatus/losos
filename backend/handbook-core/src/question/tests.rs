use super::Question;
use crate::Language;
use alloc::vec::Vec;

#[test]
fn a_question_is_its_subject() {
    let asked = Question::of("How do I back up my box?", Language::English);
    assert_eq!(*asked.words(), ["back"]);
    assert!(asked.joined().iter().any(|both| both == "backup"));
    assert!(asked.names_the_box());
}

#[test]
fn accents_do_not_matter() {
    let asked = Question::of("Zabudol som heslo, čo teraz?", Language::Slovak);
    assert_eq!(*asked.words(), ["zabud", "hesl"]);
    assert!(!asked.names_the_box());
}

#[test]
fn work_on_a_text_asks_for_nothing() {
    for (language, text) in [
        (Language::English, "Summarise this in a few sentences."),
        (Language::English, "Translate this to German"),
        (Language::Slovak, "Zhrň toto v pár vetách."),
        (Language::German, "Korrigiere die Grammatik"),
    ] {
        assert_eq!(
            *Question::of(text, language).words(),
            Vec::<&str>::new(),
            "{text}"
        );
    }
}

#[test]
fn asking_for_an_answer_is_no_subject() {
    let asked = Question::of(
        "Who answers here, and what do my files say about the lake?",
        Language::English,
    );
    assert_eq!(*asked.words(), ["fil", "lak"]);
}
