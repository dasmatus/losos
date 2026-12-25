use super::*;

#[test]
fn pins_compare_without_spacing_or_case() {
    assert!(Pin::same("ABCD 0123", "abcd0123"));
    assert!(!Pin::same("", ""));
    assert!(!Pin::same("abcd", "abce"));
}
