use super::*;

#[test]
fn the_old_value_alone_fails_the_pattern() {
    assert_eq!(not_this("losos-2"), "(?!losos\\u{2d}2$).*");
    assert_eq!(not_this(""), "(?!$).*");
}
