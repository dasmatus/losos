use super::Question;

#[test]
fn only_ok_and_its_words_are_a_good_answer() {
    assert!(Question::is_ok("ok\n") && Question::is_ok("ok\tb.local\n"));
    for bad in ["", "ok", "okay\n", "error\tkey\n"] {
        assert!(!Question::is_ok(bad), "{bad:?}");
    }
}

#[test]
fn a_line_cut_off_is_no_question() {
    for bad in [None, Some(""), Some("\n"), Some("peers")] {
        assert_eq!(Question::from_line(bad).line(), None, "{bad:?}");
    }
    let line = Question::from_line(Some("push\tab\tb.local\n")).line();
    assert_eq!(line.as_deref(), Some("push\tab\tb.local\n"));
}
