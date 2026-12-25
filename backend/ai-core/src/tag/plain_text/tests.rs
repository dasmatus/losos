use super::*;

#[test]
fn control_characters_go_and_lines_stay() {
    assert_eq!(PlainText("a\u{7}\n\tb\u{1b}c").bounded(9), "a\n\tbc");
    assert_eq!(PlainText("ééé").bounded(2), "éé");
    assert!(PlainText("a\n").has_control() && !PlainText("a b").has_control());
}
