use super::*;

#[test]
fn a_token_takes_what_it_needs_and_skips_biased_bytes() {
    let mut token = Token::new(4);
    token.feed(&[0, 248, 255, 61]);
    assert!(!token.is_full());
    token.feed(&[62, 26, 1, 1]);
    assert!(token.is_full());
    assert_eq!(token.finish(), "A9Aa");
    assert!(Token::new(0).is_full());
}

#[test]
fn bytes_are_two_digits_each() {
    assert_eq!(Hex::text(&[0, 10, 255]), "000aff");
}
