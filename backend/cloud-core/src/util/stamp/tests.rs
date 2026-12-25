use super::*;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn a_time_past_year_9999_does_not_panic() {
    assert_eq!(Stamp(i64::MAX).http(), "Fri, 31 Dec 9999 23:59:59 GMT");
    assert_eq!(
        Stamp(99_999_999_999_999_999).http(),
        "Fri, 31 Dec 9999 23:59:59 GMT"
    );
    assert_eq!(Stamp(-5).http(), "Thu, 01 Jan 1970 00:00:00 GMT");
}

#[test]
fn dates_are_written_both_ways() {
    assert_eq!(Stamp(784_111_777).http(), "Sun, 06 Nov 1994 08:49:37 GMT");
    assert_eq!(Stamp(784_111_777).iso(), "1994-11-06T08:49:37Z");
}

#[test]
fn http_dates_are_the_ones_httpdate_writes() {
    // A step of 41 days and a bit reaches every month, weekday and
    // hour many times between 1970 and 9999.
    for step in 0u64..=70_000 {
        let secs = step * 3_619_999;
        let known = httpdate::fmt_http_date(UNIX_EPOCH + Duration::from_secs(secs));
        assert_eq!(Stamp(i64::try_from(secs).unwrap()).http(), known);
    }
}
