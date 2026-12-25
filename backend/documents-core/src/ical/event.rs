//! One VEVENT, what the Calendar page reads of it.

use super::bound::Bound;
use super::duration::Duration;
use super::line::Line;
use super::person::Person;
use super::rule::Rule;
use super::text::Text;
use super::time::Time;
use super::zone::Zone;
use alloc::string::String;
use alloc::vec::Vec;

/// One VEVENT, what the Calendar page reads of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub uid: String,
    pub recurrence_id: Option<Time>,
    pub summary: String,
    pub location: String,
    pub description: String,
    pub start: Time,
    /// How long it lasts, in seconds of wall clock.
    pub length: i64,
    pub rule: Option<Rule>,
    /// The RRULE as written, also when `rule` could not be read from it.
    pub rrule: Option<String>,
    pub exdates: Vec<Time>,
    pub rdates: Vec<Time>,
    /// `CONFIRMED`, `TENTATIVE`, `CANCELLED`, or empty.
    pub status: String,
    pub organizer: Option<Person>,
    pub attendees: Vec<Person>,
    /// Reminders, in seconds before the start (negative: after it).
    pub alarms: Vec<i64>,
    pub url: String,
    /// `video` or `voice` when the event is held as a call in LosOS Chat
    /// (`X-LOSOS-CALL`).
    pub call: String,
    pub sequence: i64,
}

/// When an event starts and ends, while its lines are still being read.
#[derive(Default)]
struct Span {
    start: Option<Time>,
    end: Option<Time>,
    duration: Option<i64>,
}

impl Span {
    /// A date start's end is a date too; with neither, a date lasts a day
    /// and a time is a moment.
    fn length(&self, start: &Time) -> i64 {
        match (&self.end, self.duration) {
            (Some(end), _) if end.at > start.at => end.at - start.at,
            (_, Some(length)) if length > 0 => length,
            _ if start.is_date() => 86_400,
            _ => 0,
        }
    }
}

impl Event {
    /// An event with nothing read into it yet.
    fn empty() -> Self {
        Event {
            uid: String::new(),
            recurrence_id: None,
            summary: String::new(),
            location: String::new(),
            description: String::new(),
            start: Time {
                at: 0,
                zone: Zone::Floating,
            },
            length: 0,
            rule: None,
            rrule: None,
            exdates: Vec::new(),
            rdates: Vec::new(),
            status: String::new(),
            organizer: None,
            attendees: Vec::new(),
            alarms: Vec::new(),
            url: String::new(),
            call: String::new(),
            sequence: 0,
        }
    }

    /// One VEVENT's lines as an [`Event`]; `None` without a DTSTART.
    pub(super) fn read(lines: &[String]) -> Option<Event> {
        let mut event = Event::empty();
        let mut span = Span::default();
        let mut depth = 0usize;
        let mut in_alarm = false;
        for raw in lines {
            let line = Line::parse(raw);
            match line.name.as_str() {
                "BEGIN" => {
                    depth += 1;
                    in_alarm = depth == 2 && line.says("VALARM");
                }
                "END" => {
                    depth = depth.saturating_sub(1);
                    in_alarm = in_alarm && depth >= 2;
                }
                _ if in_alarm => event.read_alarm(&line, span.start.as_ref()),
                _ if depth == 1 => event.read_line(&line, &mut span),
                _ => {}
            }
        }
        let start = span.start.take()?;
        event.length = span.length(&start);
        event.start = start;
        Some(event)
    }

    fn read_line(&mut self, line: &Line, span: &mut Span) {
        let text = || Text::bounded(&Text::unescape(&line.value), Bound::Text.count());
        let time = || Time::read(&line.value, &line.params);
        match line.name.as_str() {
            "UID" => self.uid = Text::bounded(&line.value, 255),
            "SUMMARY" => self.summary = text(),
            "LOCATION" => self.location = text(),
            "DESCRIPTION" => self.description = text(),
            "DTSTART" => span.start = time(),
            "DTEND" => span.end = time(),
            "DURATION" => span.duration = Duration::seconds(&line.value),
            "RECURRENCE-ID" => self.recurrence_id = time(),
            "RRULE" => {
                self.rrule = Some(Text::bounded(&line.value, 500));
                self.rule = Rule::parse(&line.value);
            }
            "EXDATE" => self.exdates.extend(Event::times(line)),
            "RDATE" => self.rdates.extend(Event::times(line)),
            "STATUS" => self.status = Text::bounded(&line.value, 20).to_ascii_uppercase(),
            "ORGANIZER" => self.organizer = Person::from_line(line),
            "ATTENDEE" if self.attendees.len() < Bound::People.count() => {
                self.attendees.extend(Person::from_line(line));
            }
            "URL" => self.url = Text::bounded(&line.value, 2000),
            "X-LOSOS-CALL" => {
                let call = line.value.trim().to_ascii_lowercase();
                if call == "video" || call == "voice" {
                    self.call = call;
                }
            }
            "SEQUENCE" => self.sequence = line.value.trim().parse().unwrap_or(0),
            _ => {}
        }
    }

    /// The times of an EXDATE or RDATE line, a thousand at most.
    fn times(line: &Line) -> impl Iterator<Item = Time> + '_ {
        line.value
            .split(',')
            .take(1000)
            .filter_map(|value| Time::read(value, &line.params))
    }

    /// A VALARM's TRIGGER line, kept relative to the event's start.
    fn read_alarm(&mut self, line: &Line, start: Option<&Time>) {
        if line.name != "TRIGGER" || self.alarms.len() >= Bound::Alarms.count() {
            return;
        }
        // Relative to the start (the usual) or to the end.
        if let Some(offset) = Duration::seconds(&line.value) {
            if line
                .param("RELATED")
                .is_none_or(|related| related.eq_ignore_ascii_case("START"))
            {
                self.alarms.push(-offset);
            }
        } else if let Some(at) = Time::read(&line.value, &[]) {
            // An absolute trigger: kept relative to the start.
            if let Some(first) = start {
                self.alarms.push(first.at - at.at);
            }
        }
    }
}
