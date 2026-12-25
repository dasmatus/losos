use super::*;

#[test]
fn paths_round_trip_through_hrefs() {
    let path = "Photos/Holiday 2026/čaj & co.jpg";
    let encoded = Href::encode(path);
    assert!(!encoded.contains(' '));
    assert!(encoded.contains('/'));
    assert_eq!(Href::decode(&encoded).unwrap(), path);
    assert_eq!(Href::encode("a-b_c.d~e/f+g"), "a-b_c.d~e/f%2Bg");
    assert_eq!(Href::decode("%ff"), None);
}
