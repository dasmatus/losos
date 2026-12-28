use super::{Shape, Token};
use crate::counting_random::{CountingRandom, EmptyRandom};
use alloc::format;

#[test]
fn a_fresh_token_parses_and_differs_from_the_next() {
    let random = CountingRandom::default();
    let one = Token::fresh(&random).expect("random");
    let two = Token::fresh(&random).expect("random");
    assert_eq!(one.expose().len(), Shape::Chars.size());
    assert_eq!(Token::parse(one.expose()), Some(one.clone()));
    assert_ne!(one, two);
}

#[test]
fn no_random_bytes_is_no_token() {
    let error = Token::fresh(&EmptyRandom).expect_err("nothing to draw");
    assert_eq!(
        alloc::string::ToString::to_string(&error),
        "no random bytes for a session"
    );
}

#[test]
fn only_a_token_shape_parses() {
    assert!(Token::parse("").is_none());
    assert!(Token::parse(&"a".repeat(42)).is_none());
    assert!(Token::parse(&format!("{}=", "a".repeat(42))).is_none());
    assert!(Token::parse(&"a".repeat(43)).is_some());
}

#[test]
fn the_digest_is_hex_sha256_and_hides_the_token() {
    let token = Token::parse(&"a".repeat(43)).expect("shape");
    let digest = token.digest();
    assert_eq!(digest.len(), 64);
    assert!(!digest.contains(token.expose()));
    assert!(!format!("{token:?}").contains(token.expose()));
}
