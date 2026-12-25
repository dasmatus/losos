//! Calendar days, written `YYYY-MM-DD`.

use super::Refused;
use alloc::string::{String, ToString};
use chrono::{DateTime, Duration, NaiveDate, SecondsFormat};

/// How the tracker writes and reads days and times.
pub struct Day;

impl Day {
    /// `YYYY-MM-DD`, a calendar date and nothing else.
    #[must_use]
    pub fn valid(text: &str) -> bool {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").is_ok() && text.len() == 10
    }

    /// Take a due date the store is to keep.
    ///
    /// # Errors
    /// When it is not a day.
    pub fn check(text: &str) -> Result<(), Refused> {
        if Self::valid(text) {
            Ok(())
        } else {
            Err(Refused::Due)
        }
    }

    /// The day `days` after `text`, `None` when `text` is not a day.
    pub(super) fn after(text: &str, days: i64) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(text, "%Y-%m-%d")
            .ok()
            .map(|day| day + Duration::days(days))
    }

    /// The day, in UTC, of a time in Unix seconds.
    #[must_use]
    pub fn of(secs: i64) -> String {
        DateTime::from_timestamp(secs, 0)
            .unwrap_or_default()
            .format("%Y-%m-%d")
            .to_string()
    }

    /// A time in Unix seconds as the database keeps times, RFC 3339 in UTC.
    #[must_use]
    pub fn time(secs: i64) -> String {
        DateTime::from_timestamp(secs, 0)
            .unwrap_or_default()
            .to_rfc3339_opts(SecondsFormat::Secs, true)
    }
}

#[cfg(test)]
mod tests;
