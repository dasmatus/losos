//! Times read: from the page and from a calendar file.

use super::civil::Civil;
use super::line::Line;
use super::time::Time;
use super::zone::Zone;
use alloc::borrow::ToOwned;
use alloc::string::String;

impl Time {
    /// From the page: `2026-10-22` or `2026-10-22T08:00[:00]`, and a zone
    /// (`UTC`, an IANA name, or none for a floating wall clock).
    #[must_use]
    pub fn from_page(local: &str, zone: Option<&str>) -> Option<Time> {
        let (date, clock) = match local.split_once('T') {
            Some((day, time)) => (day, Some(time)),
            None => (local, None),
        };
        let mut parts = date.split('-');
        let year: i64 = parts.next()?.parse().ok()?;
        let month: i64 = parts.next()?.parse().ok()?;
        let day: i64 = parts.next()?.parse().ok()?;
        let date = Civil::new(year, month, day);
        if parts.next().is_some() || !(1..=9999).contains(&year) || !date.is_real() {
            return None;
        }
        let Some(clock) = clock else {
            return Some(Time {
                at: date.days() * 86_400,
                zone: Zone::Date,
            });
        };
        let at = date.days() * 86_400 + Time::page_clock(clock)?;
        let zone = match zone.map(str::trim) {
            None | Some("") => Zone::Floating,
            Some("UTC" | "Z" | "Etc/UTC") => Zone::Utc,
            Some(name) if Zone::is_name(name) => Zone::Tz(name.to_owned()),
            Some(_) => return None,
        };
        Some(Time { at, zone })
    }

    /// `08:00` or `08:00:00` in seconds.
    fn page_clock(clock: &str) -> Option<i64> {
        let mut fields = clock.split(':');
        let hour: i64 = fields.next()?.parse().ok()?;
        let minute: i64 = fields.next()?.parse().ok()?;
        let second: i64 = fields.next().map(str::parse).transpose().ok()?.unwrap_or(0);
        let real = fields.next().is_none()
            && (0..=23).contains(&hour)
            && (0..=59).contains(&minute)
            && (0..=59).contains(&second);
        real.then_some(hour * 3600 + minute * 60 + second)
    }

    /// An iCalendar DATE or DATE-TIME, with the TZID or VALUE it came with.
    pub(super) fn read(value: &str, params: &[(String, String)]) -> Option<Time> {
        let value = value.trim();
        let (date, clock) = match value.split_once('T') {
            Some((day, time)) => (day, Some(time)),
            None => (value, None),
        };
        if date.len() != 8 {
            return None;
        }
        let digits = |text: &str, from: usize, to: usize| -> Option<i64> {
            text.get(from..to)?.parse().ok()
        };
        let date = Civil::new(
            digits(date, 0, 4)?,
            digits(date, 4, 6)?,
            digits(date, 6, 8)?,
        );
        if !date.is_real() {
            return None;
        }
        let Some(clock) = clock else {
            return Some(Time {
                at: date.days() * 86_400,
                zone: Zone::Date,
            });
        };
        let utc = clock.ends_with('Z');
        let clock = clock.trim_end_matches('Z');
        let secs = digits(clock, 0, 2)? * 3600 + digits(clock, 2, 4)? * 60 + digits(clock, 4, 6)?;
        let zone = if utc {
            Zone::Utc
        } else {
            Line::param_in(params, "TZID").map_or(Zone::Floating, Zone::of_tzid)
        };
        Some(Time {
            at: date.days() * 86_400 + secs,
            zone,
        })
    }
}
