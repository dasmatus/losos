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
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(
    get(
        summary,
        location,
        description,
        repeat,
        organizer,
        attendees,
        alarms,
        call,
        keep_repeat
    ),
    set(summary, end, repeat, organizer, attendees, keep_repeat),
    edit(attendees),
    with(
        summary, location, start, end, zone, organizer, attendees, alarms, call
    )
)]
#[serde(default, rename_all = "camelCase")]
pub struct Fields {
    summary: String,
    location: String,
    description: String,
    /// `2026-10-22` (all day) or `2026-10-22T08:00`.
    start: String,
    end: String,
    /// The zone of both times; none for all-day events.
    zone: Option<String>,
    repeat: Option<Repeat>,
    organizer: Option<Person>,
    attendees: Vec<Person>,
    /// Minutes before the start.
    alarms: Vec<i64>,
    /// `video`, `voice` or empty.
    call: String,
    /// Without `repeat`: keep the repeat the event has, which the page
    /// could not show (a rule of its own, a phone's RDATEs).
    keep_repeat: bool,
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
        if end.at() < start.at() || (start.is_date() && end.at() == start.at()) {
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
            OwnLines::build()
                .uid(uid)
                .sequence(0)
                .now(now)
                .answered(&[])
                .exdates(&[])
                .done()
                .of(self)?,
        );
        lines.push("END:VEVENT".into());
        lines.push("END:VCALENDAR".into());
        Ok(Line::join(&lines))
    }
}
