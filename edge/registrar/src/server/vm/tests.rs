use super::*;

#[test]
fn a_single_byte_range_is_served_and_anything_else_is_the_whole_file() {
    assert_eq!(parse_range("bytes=0-99", 1000), Range::Bytes(0, 100));
    assert_eq!(parse_range("bytes=900-", 1000), Range::Bytes(900, 1000));
    assert_eq!(parse_range("bytes=-100", 1000), Range::Bytes(900, 1000));
    assert_eq!(parse_range("bytes=990-5000", 1000), Range::Bytes(990, 1000));
    assert_eq!(parse_range("bytes=1000-", 1000), Range::Unsatisfiable);
    assert_eq!(parse_range("bytes=0-1,5-9", 1000), Range::Ignored);
    assert_eq!(parse_range("items=0-1", 1000), Range::Ignored);
    assert_eq!(parse_range("bytes=9-1", 1000), Range::Ignored);
}
