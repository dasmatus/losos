use super::Clean;
use alloc::string::String;
use alloc::vec::Vec;

struct Shown;

impl Shown {
    fn lines(bytes: &[u8]) -> Vec<String> {
        Clean::read(bytes).lines().map(String::from).collect()
    }
}

#[test]
fn escape_codes_are_gone() {
    assert_eq!(
        Shown::lines(b"\x1b[0;1;32m  OK  \x1b[0m Started\r\n\x1b(B\x1b=\x1b[2Jnext\n"),
        ["OK   Started", "next"]
    );
    assert_eq!(
        Shown::lines(b"\x1b]0;title\x07a\x1b]8;;https://x.example\x1b\\b\n"),
        ["ab"]
    );
}

#[test]
fn an_unfinished_escape_code_hides_only_its_line() {
    assert_eq!(Shown::lines(b"a\x1b]0;never ends\nb\n"), ["a", "b"]);
    assert_eq!(Shown::lines(b"a\x1b[31\nb\x1b"), ["a", "b"]);
    assert_eq!(Shown::lines(b"\x1b\nb\x1b["), ["b"]);
}

#[test]
fn broken_text_is_still_text() {
    assert_eq!(
        Shown::lines(b"\xff\xfeCode\x00\x08\n\xe2\x82\n"),
        ["\u{fffd}\u{fffd}Code", "\u{fffd}"]
    );
}

#[test]
fn a_problem_is_the_last_line_cut_to_200_characters() {
    let words = |bytes: &[u8]| Clean::read(bytes).last_words();
    assert_eq!(
        words(b"starting\nError: no KVM\n \n\n").as_deref(),
        Some("Error: no KVM")
    );
    assert_eq!(words(b" \n\r\n"), None);
    let long = "\u{e9}".repeat(300);
    assert_eq!(words(long.as_bytes()), Some("\u{e9}".repeat(200)));
}
