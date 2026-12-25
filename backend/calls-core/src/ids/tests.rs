//! The shapes of ids.

use super::*;

#[test]
fn user_ids_are_checked_for_shape() {
    assert!(UserId::parse("@matus:mattbox.home.arpa").is_ok());
    assert!(UserId::parse("@eva:[::1]:8448").is_ok());
    for bad in [
        "matus:box",
        "@:box",
        "@matus",
        "@Matus:box",
        "@ma tus:box",
        "@m:",
    ] {
        assert_eq!(UserId::parse(bad), Err(Refusal::BadUser), "{bad}");
    }
    assert_eq!(
        UserId::parse("@eva:kitchenbox.home.arpa").unwrap().server(),
        "kitchenbox.home.arpa"
    );
}

#[test]
fn call_ids_are_32_lowercase_hex() {
    assert!(CallId::parse(&"a".repeat(32)).is_ok());
    assert!(CallId::parse(&"A".repeat(32)).is_err());
    assert!(CallId::parse("../../etc").is_err());
    assert!(CallId::parse(&"a".repeat(31)).is_err());
}

#[test]
fn random_bits_make_a_call_id() {
    let mut bits = [0; 16];
    bits[1] = 0xab;
    let hex = CallId::hex(bits);
    assert_eq!(hex, "00ab0000000000000000000000000000");
    assert_eq!(CallId::parse(&hex), Ok(CallId(hex.clone())));
}
