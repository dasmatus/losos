use super::Count;

#[test]
fn three_tries_are_counted_and_a_damaged_count_is_none() {
    assert_eq!(Count::read(None), Count::read(Some("x")));
    assert_eq!(Count::read(None).next(), "1");
    assert_eq!(Count::read(Some("2\n")).next(), "3");
    assert!(Count::read(Some("2")).left().is_ok());
    assert!(Count::read(Some("3")).left().is_err());
}
