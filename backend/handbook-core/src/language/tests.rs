use super::Language;

#[test]
fn endings_come_off() {
    for (language, word, stem) in [
        (Language::English, "backups", "backup"),
        (Language::English, "passwords", "passwor"),
        (Language::English, "running", "runn"),
        (Language::English, "access", "access"),
        (Language::English, "used", "used"),
        (Language::Slovak, "zalohujem", "zaloh"),
        (Language::Slovak, "zaloha", "zaloh"),
        (Language::German, "passworter", "passw"),
        (Language::English, "app", "app"),
    ] {
        assert_eq!(language.stem(word), stem, "{word}");
    }
}

#[test]
fn a_code_names_its_language_and_its_file() {
    assert_eq!(Language::of("sk").file(), "sk.json");
    assert_eq!(Language::of("de").file(), "de.json");
    assert_eq!(Language::of("fr").file(), "en.json");
}

#[test]
fn every_language_is_tried_once() {
    for first in [Language::English, Language::Slovak, Language::German] {
        let order = first.then_the_others();
        assert_eq!(order[0], first);
        assert!(order[1] != first && order[2] != first && order[1] != order[2]);
    }
}
