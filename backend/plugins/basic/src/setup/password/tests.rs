use super::*;
use losos_page::i18n::Locale;

#[test]
fn the_first_broken_rule_is_named() {
    let messages = Messages::from_pairs(Locale::En, &[]);
    let problem = |text: &str| Password(text).problem(&messages);
    assert_eq!(problem("Correct-Horse-9"), None);
    assert_eq!(problem("Žltý-kôň-na-9"), None);
    for (text, key) in [
        ("Short-1", "tooShort"),
        ("CORRECT-HORSE-9", "noLower"),
        ("correct-horse-9", "noUpper"),
        ("Correct-Horse-x", "noDigit"),
        ("Correct Horse 9", "noSymbol"),
        ("Correct-\nHorse-9", "control"),
    ] {
        assert_eq!(problem(text), Some(format!("wizard.password.{key}")));
    }
    assert!(problem(&"Aa1-".repeat(80)).is_some_and(|text| text.ends_with("tooLong")));
}

#[test]
fn names_are_lower_case_and_short() {
    assert!(Password::name_fits("matus.2-x_y"));
    for bad in ["", "Matus", "9a", "ma tus", "ž", &"a".repeat(33)] {
        assert!(!Password::name_fits(bad), "{bad}");
    }
}
