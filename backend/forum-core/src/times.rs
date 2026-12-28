//! Seconds since 1970 in the shapes a page, a document and a header want.

use alloc::string::{String, ToString};
use chrono::DateTime;

/// One moment, written out in UTC.
pub struct Times;

impl Times {
    fn format(secs: i64, shape: &str) -> String {
        DateTime::from_timestamp(secs, 0)
            .unwrap_or_default()
            .format(shape)
            .to_string()
    }

    /// Seconds since 1970 as an RFC 3339 time in UTC.
    #[must_use]
    pub fn rfc3339(secs: i64) -> String {
        Times::format(secs, "%Y-%m-%dT%H:%M:%SZ")
    }

    /// An HTTP date, as `Date:` carries it.
    #[must_use]
    pub fn http_date(secs: i64) -> String {
        Times::format(secs, "%a, %d %b %Y %H:%M:%S GMT")
    }

    /// The day and the minute, as a page shows them.
    #[must_use]
    pub fn page(secs: i64) -> String {
        Times::format(secs, "%Y-%m-%d %H:%M")
    }
}

#[cfg(test)]
mod tests;
