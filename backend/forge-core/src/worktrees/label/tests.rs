use super::*;

#[test]
fn a_label_is_one_short_line() {
    assert_eq!(Label::clean(" laptop ").as_deref(), Some("laptop"));
    assert_eq!(Label::clean("  "), None);
    assert_eq!(Label::clean("a\u{7}b"), None);
    assert!(Label::clean(&"x".repeat(100)).is_some());
    assert_eq!(Label::clean(&"x".repeat(101)), None);
}
