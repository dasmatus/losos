use super::*;

#[test]
fn dates_are_days() {
    assert!(Day::valid("2026-10-22"));
    assert!(!Day::valid("2026-13-01"));
    assert!(!Day::valid("2026-10-22T00:00"));
    assert_eq!(
        Day::check("soon").unwrap_err().to_string(),
        "a due date is YYYY-MM-DD"
    );
}

#[test]
fn unix_seconds_become_days_and_times() {
    assert_eq!(Day::of(1_762_000_000), "2025-11-01");
    assert_eq!(Day::time(1_760_000_100), "2025-10-09T08:55:00Z");
}
