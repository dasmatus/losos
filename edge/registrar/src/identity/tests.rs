use super::*;

#[test]
fn hex_round_trips_and_rejects_garbage() {
    assert_eq!(to_hex(&[0, 15, 255]), "000fff");
    assert_eq!(from_hex("000fff"), Some(vec![0, 15, 255]));
    assert_eq!(from_hex("0"), None);
    assert_eq!(from_hex("zz"), None);
    // Non-ASCII of even length is refused, not a slice off a char boundary.
    assert_eq!(from_hex("a\u{e9}a"), None);
}

#[test]
fn a_made_key_loads_back_and_signs() {
    let (pkcs8, public) = keygen().unwrap();
    let pair = load_key(&pkcs8).unwrap();
    assert_eq!(public.len(), 64);
    assert_eq!(sign(&pair, b"x").len(), 128);
    assert!(load_key("zz").is_err());
}
