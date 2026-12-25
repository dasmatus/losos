use super::BlobText;

#[test]
fn bytes_are_two_digits_each() {
    assert_eq!(BlobText::literal(&[]), "X''");
    assert_eq!(BlobText::literal(&[0x00, 0xff]), "X'00FF'");
}
