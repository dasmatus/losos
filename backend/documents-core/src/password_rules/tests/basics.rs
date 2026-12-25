//! The rules every password keeps, each with its sentence.

use alloc::string::{String, ToString};

use losos_people_core::password::Secret;

fn text(bytes: &[u8]) -> String {
    String::from_utf8(alloc::vec::Vec::from(bytes)).expect("a UTF-8 sample")
}

fn keep(password: &str) -> Result<(), String> {
    Secret::chosen(password).map(drop)
}

#[test]
fn each_broken_rule_is_named_in_order() {
    for (line, (password, why)) in [
        (
            text(&[0x53, 0x68, 0x6F, 0x72, 0x74, 0x2D, 0x31]),
            "password must be at least 12 characters (got 7)",
        ),
        (
            text(&[
                0x41, 0x4C, 0x4C, 0x55, 0x50, 0x50, 0x45, 0x52, 0x2D, 0x31, 0x32, 0x33, 0x34,
            ]),
            "password must contain a lower-case letter",
        ),
        (
            text(&[
                0x61, 0x6C, 0x6C, 0x6C, 0x6F, 0x77, 0x65, 0x72, 0x2D, 0x31, 0x32, 0x33, 0x34,
            ]),
            "password must contain an upper-case letter",
        ),
        (
            text(&[
                0x4E, 0x6F, 0x2D, 0x64, 0x69, 0x67, 0x69, 0x74, 0x73, 0x2D, 0x68, 0x65, 0x72, 0x65,
            ]),
            "password must contain a digit",
        ),
        (
            text(&[
                0x53, 0x61, 0x6C, 0x6D, 0x6F, 0x6E, 0x20, 0x72, 0x69, 0x76, 0x65, 0x72, 0x20, 0x34,
                0x32,
            ]),
            "password must contain a symbol (anything that is not a letter or a digit, such as - or !)",
        ),
        (
            text(&[
                0x53, 0x61, 0x6C, 0x6D, 0x6F, 0x6E, 0x2D, 0x72, 0x69, 0x76, 0x65, 0x72, 0x0A, 0x34,
                0x32,
            ]),
            "password must not contain control characters (found U+000A)",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(keep(&password), Err(why.to_string()), "case {line}: {why}");
    }
}

#[test]
fn length_is_characters_at_one_end_and_bytes_at_the_other() {
    let unicode = text(&[
        0xC5, 0xBD, 0x6C, 0x74, 0xC3, 0xBD, 0x2D, 0x4B, 0xC3, 0xB4, 0xC5, 0x88, 0x2D, 0x31, 0x32,
        0x33,
    ]);
    assert_eq!(keep(&unicode), Ok(()));
    let longest = text(&[0x41, 0x61, 0x31, 0x2D]).repeat(64);
    assert_eq!(keep(&longest), Ok(()));
    let mut too_long = longest.clone();
    too_long.push_str(&text(&[0x78]));
    assert_eq!(
        keep(&too_long),
        Err("password must be at most 256 bytes".to_string())
    );
}

#[test]
fn letters_and_symbols_of_any_script_count() {
    let mut unicode = text(&[0xC3, 0x9F]).repeat(10);
    unicode.push_str(&text(&[0xC5, 0xBD, 0x31, 0xE2, 0x82, 0xAC]));
    assert_eq!(keep(&unicode), Ok(()));
}
