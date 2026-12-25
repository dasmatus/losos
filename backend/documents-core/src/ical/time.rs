//! A time as a calendar file means it, and how it is written.

use super::civil::Civil;
use super::line::Line;
use super::zone::Zone;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

/// A time as the file wrote it: seconds of wall clock since 1970-01-01
/// 00:00 (as if that wall clock were UTC), and how they are meant.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Time {
    at: i64,
    zone: Zone,
}

impl Time {
    #[must_use]
    pub fn is_date(&self) -> bool {
        self.zone == Zone::Date
    }

    /// The day number the time is on.
    pub(super) fn day(&self) -> i64 {
        self.at.div_euclid(86_400)
    }

    /// The date, and the hours, minutes and seconds of the day.
    fn split(&self) -> (Civil, [i64; 3]) {
        let secs = self.at.rem_euclid(86_400);
        (
            Civil::of_days(self.day()),
            [secs / 3600, secs / 60 % 60, secs % 60],
        )
    }

    /// `2026-10-22` for a date, `2026-10-22T08:00:00` otherwise.
    #[must_use]
    pub fn local(&self) -> String {
        let (date, [hour, minute, second]) = self.split();
        let (year, month, day) = date.into_parts();
        if self.is_date() {
            format!("{year:04}-{month:02}-{day:02}")
        } else {
            format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
        }
    }

    /// The zone the page turns the wall clock into a moment with: `UTC`,
    /// an IANA name, or nothing (the reader's own, and dates).
    #[must_use]
    pub fn zone_name(&self) -> Option<String> {
        match &self.zone {
            Zone::Utc => Some("UTC".into()),
            Zone::Tz(name) => Some(name.clone()),
            Zone::Date | Zone::Floating => None,
        }
    }

    /// The value as a file writes it, `20261022T080000Z` for a moment.
    pub(super) fn value(&self) -> String {
        let (date, [hour, minute, second]) = self.split();
        let (year, month, day) = date.into_parts();
        let date = format!("{year:04}{month:02}{day:02}");
        match &self.zone {
            Zone::Date => date,
            Zone::Utc => format!("{date}T{hour:02}{minute:02}{second:02}Z"),
            Zone::Floating | Zone::Tz(_) => format!("{date}T{hour:02}{minute:02}{second:02}"),
        }
    }

    /// The DTSTART-like line for this time.
    pub(super) fn property(&self, name: &str) -> String {
        let params = match &self.zone {
            Zone::Date => ";VALUE=DATE".to_owned(),
            Zone::Floating | Zone::Utc => String::new(),
            Zone::Tz(zone) => format!(";TZID={}", Line::param_value(zone)),
        };
        format!("{name}{params}:{}", self.value())
    }

    /// The moment `now` as an iCalendar DATE-TIME.
    pub(super) fn stamp(now: i64) -> String {
        Time {
            at: now,
            zone: Zone::Utc,
        }
        .value()
    }
}
