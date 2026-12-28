//! Seconds since the epoch as the dates `WebDAV` writes.

use alloc::string::{String, ToString};
use chrono::DateTime;

/// A moment in seconds since the epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Stamp(i64);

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
mod tests;
