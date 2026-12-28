use std::format;
use std::string::String;
use std::vec::Vec;

use super::Unfold;

/// The lines of `text`.
fn lines(text: &str) -> Vec<String> {
    Unfold::lines(text)
}

#[test]
fn folds_and_soft_breaks_are_undone() {
    assert_eq!(
        lines("FN:Eva\r\n  Nov\r\n\tak\r\n\r\nTEL:1\r\n"),
        ["FN:Eva Novak", "TEL:1"]
    );
    assert_eq!(
        lines("NOTE;ENCODING=quoted-printable:a=\nb=\n c\nX:1"),
        ["NOTE;ENCODING=quoted-printable:ab c", "X:1"]
    );
    // Only the parameters can say quoted-printable, not the value.
    assert_eq!(
        lines("NOTE:QUOTED-PRINTABLE=\nX:1="),
        ["NOTE:QUOTED-PRINTABLE=", "X:1="]
    );
    assert_eq!(lines(" \n\n"), [] as [&str; 0]);
}

#[test]
fn the_words_are_found_across_a_fold() {
    assert_eq!(
        lines("NOTE;ENCODING=QUOTED-\n PRINTABLE:a=\nb"),
        ["NOTE;ENCODING=QUOTED-PRINTABLE:ab"]
    );
    assert_eq!(
        lines("NOTE;QUOTED-PRINTABLE;é=\n;CHARSET=UTF-8:a=\nb"),
        ["NOTE;QUOTED-PRINTABLE;é;CHARSET=UTF-8:ab"]
    );
}

/// The parameters never end, so the whole line stays under search.
#[test]
fn a_long_line_without_a_colon_is_searched_once() {
    let pieces = 200_000;
    let mut line = Unfold::default();
    line.add("QUOTED-PRINTABLE");
    for _ in 0..pieces {
        let before = line.searched;
        line.add("abc=");
        assert!(line.soft_break());
        assert_eq!(line.searched, before + 3, "it starts over");
    }
    let text = format!("QUOTED-PRINTABLE=\n{}", "abc=\n".repeat(pieces));
    assert_eq!(lines(&text), [line.text]);
}
