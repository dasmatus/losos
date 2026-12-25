//! Invitations, the iTIP (RFC 5546) messages they travel in.

use super::calendar::Calendar;
use super::component::Component;
use super::line::Line;
use super::person::Person;
use super::time::Time;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// An event sent to its guests, and what they say to it.
pub struct Invitation;

impl Invitation {
    /// The invitation to send the guests: the object's events under
    /// `METHOD:REQUEST`, without the organizer's reminders.
    #[must_use]
    pub fn request(object: &str) -> String {
        let (head, components) = Component::all(&Line::unfold(object));
        let mut out = vec!["BEGIN:VCALENDAR".to_owned()];
        out.extend(
            head.into_iter()
                .filter(|line| *Line::parse(line).name() != "METHOD"),
        );
        out.push("METHOD:REQUEST".into());
        for component in components {
            out.extend(component.without_alarms());
        }
        out.push("END:VCALENDAR".into());
        Line::join(&out)
    }

    /// The same text with `email`'s PARTSTAT set to `status` in every event
    /// of it, and `METHOD` dropped. `None` when `email` is not an attendee.
    #[must_use]
    pub fn answered(text: &str, email: &str, status: &str) -> Option<String> {
        let email = email.trim().to_ascii_lowercase();
        let mut found = false;
        let mut out = Vec::new();
        for line in Line::unfold(text) {
            let parsed = Line::parse(&line);
            if *parsed.name() == "METHOD" {
                continue;
            }
            if *parsed.name() == "ATTENDEE" && Invitation::is_for(&parsed, &email) {
                found = true;
                out.push(Invitation::with_answer(parsed, status));
            } else {
                out.push(line);
            }
        }
        found.then(|| Line::join(&out))
    }

    /// The answer to an invitation from `email`: `METHOD:REPLY` with only
    /// the lines RFC 5546 asks a reply to carry.
    #[must_use]
    pub fn reply(invite: &str, email: &str, status: &str, now: i64) -> Option<String> {
        let email = email.trim().to_ascii_lowercase();
        let (_, components) = Component::all(&Line::unfold(invite));
        let mut out = Calendar::opening();
        out.push("METHOD:REPLY".into());
        let mut any = false;
        for component in components {
            if *component.name() != "VEVENT" {
                continue;
            }
            let (kept, answer) = Invitation::reply_lines(&component, &email, status);
            let Some(answer) = answer else { continue };
            any = true;
            out.push("BEGIN:VEVENT".into());
            out.push(format!("DTSTAMP:{}", Time::stamp(now)));
            out.extend(kept);
            out.push(answer);
            out.push("END:VEVENT".into());
        }
        out.push("END:VCALENDAR".into());
        any.then(|| Line::join(&out))
    }

    /// The event's lines a reply carries, and `email`'s own answered.
    fn reply_lines(
        component: &Component,
        email: &str,
        status: &str,
    ) -> (Vec<String>, Option<String>) {
        let mut kept = Vec::new();
        let mut answer = None;
        let mut depth = 0usize;
        for line in component.lines() {
            let parsed = Line::parse(line);
            match parsed.name().as_str() {
                "BEGIN" => depth += 1,
                "END" => depth = depth.saturating_sub(1),
                _ if depth != 1 => {}
                "UID" | "RECURRENCE-ID" | "SEQUENCE" | "ORGANIZER" | "DTSTART" | "DTEND"
                | "DURATION" | "SUMMARY" => kept.push(line.clone()),
                "ATTENDEE" if Invitation::is_for(&parsed, email) => {
                    answer = Some(Invitation::with_answer(parsed, status));
                }
                _ => {}
            }
        }
        (kept, answer)
    }

    fn is_for(attendee: &Line, email: &str) -> bool {
        Person::from_line(attendee).is_some_and(|person| *person.email() == email)
    }

    /// An `ATTENDEE` line with the answer in it, asking for no other.
    fn with_answer(mut attendee: Line, status: &str) -> String {
        attendee.set_param("PARTSTAT", status);
        attendee.params_mut().retain(|(key, _)| key != "RSVP");
        attendee.text()
    }
}
