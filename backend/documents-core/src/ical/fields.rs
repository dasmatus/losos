//! An event as the page sends it, and a new calendar object made from it.

use super::calendar::Calendar;
use super::line::Line;
use super::own_lines::OwnLines;
use super::person::Person;
use super::repeat::Repeat;
use super::time::Time;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

/// An event as the page sends it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Fields {
    pub summary: String,
    pub location: String,
    pub description: String,
    /// `2026-10-22` (all day) or `2026-10-22T08:00`.
    pub start: String,
    pub end: String,
    /// The zone of both times; none for all-day events.
    pub zone: Option<String>,
    pub repeat: Option<Repeat>,
    pub organizer: Option<Person>,
    pub attendees: Vec<Person>,
    /// Minutes before the start.
    pub alarms: Vec<i64>,
    /// `video`, `voice` or empty.
    pub call: String,
    /// Without `repeat`: keep the repeat the event has, which the page
    /// could not show (a rule of its own, a phone's RDATEs).
    pub keep_repeat: bool,
}

impl Fields {
    pub(super) fn times(&self) -> Result<(Time, Time), String> {
        let all_day = !self.start.contains('T');
        let zone = if all_day { None } else { self.zone.as_deref() };
        let start = Time::from_page(&self.start, zone).ok_or("the start is not a date or time")?;
        let end = Time::from_page(&self.end, zone).ok_or("the end is not a date or time")?;
        if start.is_date() != end.is_date() {
            return Err("the start and end are not both days or both times".into());
        }
        if end.at < start.at || (start.is_date() && end.at == start.at) {
            return Err("the event ends before it starts".into());
        }
        Ok((start, end))
    }

    /// A new calendar object holding this one event.
    /// # Errors
    /// With a sentence that says which field is wrong.
    pub fn create(&self, uid: &str, now: i64) -> Result<String, String> {
        let mut lines = Calendar::opening();
        lines.push("CALSCALE:GREGORIAN".into());
        lines.push("BEGIN:VEVENT".into());
        lines.extend(
            OwnLines {
                uid,
                sequence: 0,
                now,
                answered: &[],
                exdates: &[],
            }
            .of(self)?,
        );
        lines.push("END:VEVENT".into());
        lines.push("END:VCALENDAR".into());
        Ok(Line::join(&lines))
    }
}
