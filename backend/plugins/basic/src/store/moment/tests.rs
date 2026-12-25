use super::{Expiry, Moment};

#[test]
fn times_are_written_as_the_box_reads_them() {
    assert_eq!(Moment(0).iso(), "1970-01-01T00:00:00Z");
    assert_eq!(Moment(951_782_400).iso(), "2000-02-29T00:00:00Z");
    assert_eq!(Moment(1_798_812_185).iso(), "2027-01-01T14:03:05Z");
    assert_eq!(Moment::day("2026-12-21T14:03:00Z"), "2026-12-21");
}

#[test]
fn a_link_lives_as_long_as_was_picked() {
    assert_eq!(
        Expiry::Day.after(0).as_deref(),
        Some("1970-01-02T00:00:00Z")
    );
    assert_eq!(
        Expiry::named(Some("month")).after(0).as_deref(),
        Some("1970-01-31T00:00:00Z")
    );
    assert_eq!(Expiry::Never.after(0), None);
    assert!(Expiry::named(Some("year")) == Expiry::Week);
}
