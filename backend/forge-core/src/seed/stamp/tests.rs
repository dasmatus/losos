use super::Stamp;

#[test]
fn seconds_become_a_date() {
    assert_eq!(Stamp::from_unix(0), "1970-01-01T00:00:00Z");
    assert_eq!(Stamp::from_unix(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(Stamp::from_unix(1_767_225_599), "2025-12-31T23:59:59Z");
}
