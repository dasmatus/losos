use super::Moment;

#[test]
fn every_site_ends_up_in_utc() {
    for (theirs, ours) in [
        ("2026-01-02T03:04:05Z", "2026-01-02T03:04:05Z"),
        ("2026-01-02T03:04:05.678Z", "2026-01-02T03:04:05Z"),
        ("2026-01-02T03:04:05+02:00", "2026-01-02T01:04:05Z"),
        ("2026-01-02T03:04:05.123456+00:00", "2026-01-02T03:04:05Z"),
        ("yesterday", "yesterday"),
    ] {
        assert_eq!(Moment::utc(theirs), ours);
    }
}
