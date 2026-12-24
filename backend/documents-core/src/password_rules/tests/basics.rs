//! The rules every password keeps, each with its sentence.

use alloc::string::{String, ToString};

use losos_people_core::password::Secret;

fn keep(password: &str) -> Result<(), String> {
    Secret::chosen(password).map(drop)
}

#[test]
fn each_broken_rule_is_named_in_order() {
    for (password, why) in [
        ("Short-1", "password must be at least 12 characters (got 7)"),
        ("ALLUPPER-1234", "password must contain a lower-case letter"),
        ("alllower-1234", "password must contain an upper-case letter"),
        ("No-digits-here", "password must contain a digit"),
        (
            "Salmon river 42",
            "password must contain a symbol (anything that is not a letter or a digit, such as - or !)",
        ),
        (
            "Salmon-river\n42",
            "password must not contain control characters (found U+000A)",
        ),
    ] {
        assert_eq!(keep(password), Err(why.to_string()), "{password:?}");
    }
}

#[test]
fn length_is_characters_at_one_end_and_bytes_at_the_other() {
    assert_eq!(keep("Žltý-Kôň-123"), Ok(()));
    let longest = "Aa1-".repeat(64);
    assert_eq!(keep(&longest), Ok(()));
    assert_eq!(
        keep(&(longest + "x")),
        Err("password must be at most 256 bytes".to_string())
    );
}

#[test]
fn letters_and_symbols_of_any_script_count() {
    assert_eq!(keep("ßßßßßßßßßßŽ1€"), Ok(()));
}
