use super::*;

#[test]
fn hex_is_two_lower_case_digits_a_byte() {
    assert_eq!(Hex::of(&[0, 0x0f, 0xab]), "000fab");
    assert_eq!(Hex::of(&[]), "");
    assert_eq!(Hex::of(&[7; 20]).len(), 40);
}

#[test]
fn hashes_match_only_whole_and_alike() {
    let hash = Hex::of(&[0xa5; 32]);
    assert!(TokenHash::matches(&hash, &hash));
    assert!(!TokenHash::matches(&Hex::of(&[0xa4; 32]), &hash));
    assert!(!TokenHash::matches("short", &hash));
    assert!(!TokenHash::matches("", &hash));
}
