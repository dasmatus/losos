use super::PercentEncode;

#[test]
fn every_byte_outside_the_unreserved_set_is_encoded() {
    assert_eq!("losos".percent_encoded(), "losos");
    assert_eq!("a b&c=d".percent_encoded(), "a%20b%26c%3Dd");
    assert_eq!("-_.~".percent_encoded(), "-_.~");
    assert_eq!("é".percent_encoded(), "%C3%A9");
}
