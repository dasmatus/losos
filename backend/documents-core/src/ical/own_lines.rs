//! The lines of a VEVENT the page owns. A rewrite replaces these and keeps
//! every other line a client wrote.

use super::bound::Bound;
use super::fields::Fields;
use super::person::Person;
use super::text::Text;
use super::time::Time;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// What the page's lines need besides its fields.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(super) struct OwnLines<'a> {
    uid: &'a str,
    sequence: i64,
    now: i64,
    /// The attendees the event had, with their answers.
    answered: &'a [Person],
    exdates: &'a [String],
}

impl OwnLines<'_> {
    /// Whether a line of this name is the page's.
    pub(super) fn has(name: &str) -> bool {
        matches!(
            name,
            "UID"
                | "DTSTAMP"
                | "SUMMARY"
                | "LOCATION"
                | "DESCRIPTION"
                | "DTSTART"
                | "DTEND"
                | "DURATION"
                | "RRULE"
                | "EXDATE"
                | "ORGANIZER"
                | "ATTENDEE"
                | "X-LOSOS-CALL"
                | "SEQUENCE"
                | "LAST-MODIFIED"
        )
    }

    /// The page's own lines for `fields`, alarms included.
    pub(super) fn of(&self, fields: &Fields) -> Result<Vec<String>, String> {
        let (start, end) = fields.times()?;
        let stamp = Time::stamp(self.now);
        let mut out = vec![
            format!("UID:{}", self.uid),
            format!("DTSTAMP:{stamp}"),
            format!("LAST-MODIFIED:{stamp}"),
            format!("SEQUENCE:{}", self.sequence),
            start.property("DTSTART"),
            end.property("DTEND"),
        ];
        let summary = Text::bounded(fields.summary(), Bound::Text.count());
        if summary.is_empty() {
            return Err("the event needs a title".into());
        }
        let summary = Text::escape(&summary);
        out.push(format!("SUMMARY:{summary}"));
        for (name, text) in [
            ("LOCATION", fields.location()),
            ("DESCRIPTION", fields.description()),
        ] {
            let text = Text::bounded(text, Bound::Text.count());
            if !text.is_empty() {
                out.push(format!("{name}:{}", Text::escape(&text)));
            }
        }
        if let Some(repeat) = fields.repeat() {
            out.push(format!("RRULE:{}", repeat.rule(&start)?.text()));
            out.extend(self.exdates.iter().cloned());
        }
        self.guests(fields, &mut out)?;
        match fields.call().as_str() {
            "video" | "voice" => out.push(format!("X-LOSOS-CALL:{}", fields.call())),
            "" => {}
            _ => return Err("a call is video or voice".into()),
        }
        OwnLines::alarms(fields, &summary, &mut out);
        Ok(out)
    }

    /// The organizer and the attendees, when anyone is invited.
    fn guests(&self, fields: &Fields, out: &mut Vec<String>) -> Result<(), String> {
        if fields.attendees().is_empty() {
            return Ok(());
        }
        let organizer = fields
            .organizer()
            .as_ref()
            .ok_or("an event with guests needs an organizer")?
            .cleaned()?;
        out.push(organizer.line("ORGANIZER", false));
        let mut seen = BTreeSet::new();
        for guest in fields.attendees().iter().take(Bound::People.count()) {
            let mut guest = guest.cleaned()?;
            if !seen.insert(guest.email().clone()) {
                continue;
            }
            // Someone who already answered keeps their answer; the
            // organizer is there as having said yes.
            guest.set_status(if *guest.email() == *organizer.email() {
                "ACCEPTED".into()
            } else {
                self.answered
                    .iter()
                    .find(|before| *before.email() == *guest.email())
                    .map_or_default(|before| before.status().clone())
            });
            out.push(guest.line("ATTENDEE", true));
        }
        Ok(())
    }

    /// The reminders; `summary` is already escaped.
    fn alarms(fields: &Fields, summary: &str, out: &mut Vec<String>) {
        let minutes: BTreeSet<i64> = fields
            .alarms()
            .iter()
            .copied()
            .filter(|minutes| (0..=40_320).contains(minutes))
            .collect();
        for minutes in minutes.into_iter().take(Bound::Alarms.count()) {
            out.push("BEGIN:VALARM".into());
            out.push("ACTION:DISPLAY".into());
            out.push(format!("DESCRIPTION:{summary}"));
            out.push(format!("TRIGGER:-PT{minutes}M"));
            out.push("END:VALARM".into());
        }
    }
}
