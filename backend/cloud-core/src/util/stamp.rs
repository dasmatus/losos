//! Seconds since the epoch as the dates `WebDAV` writes.

use alloc::string::{String, ToString};
use chrono::DateTime;

/// A moment in seconds since the epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp(pub i64);

impl Stamp {
    /// 9999-12-31T23:59:59Z, the last moment an HTTP date can name.
    const fn last() -> i64 {
        253_402_300_799
    }

    fn written(secs: i64, format: &str) -> String {
        DateTime::from_timestamp(secs, 0)
            .unwrap_or_default()
            .format(format)
            .to_string()
    }

    /// `Sun, 06 Nov 1994 08:49:37 GMT`, the date format of
    /// `getlastmodified` and `Last-Modified`. A file's time comes from the
    /// client (`X-OC-Mtime`) or from the disk, so it is held to the years
    /// an HTTP date has: 1970 to 9999.
    #[must_use]
    pub fn http(self) -> String {
        Self::written(self.0.clamp(0, Self::last()), "%a, %d %b %Y %H:%M:%S GMT")
    }

    /// `1994-11-06T08:49:37Z`, for `creationdate`.
    #[must_use]
    pub fn iso(self) -> String {
        Self::written(self.0, "%Y-%m-%dT%H:%M:%SZ")
    }
}

#[cfg(test)]
mod tests {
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
}
