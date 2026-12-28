use super::Encoded;

#[test]
fn encoding_keeps_only_unreserved_bytes() {
    assert_eq!("@matus:mattbox.local".encoded(), "%40matus%3Amattbox.local");
    assert_eq!("!abc:h".encoded(), "%21abc%3Ah");
    assert_eq!("$ev/../x".encoded(), "%24ev%2F..%2Fx");
}
