//! What a calendar file holds.

use super::component::Component;
use super::duration::Duration;
use super::event::Event;
use super::line::Line;
use super::text::Text;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// What a calendar file holds.
#[derive(Debug, Default, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(method, name, refresh, events), take(name, events))]
pub struct Calendar {
    /// iTIP's `METHOD` (`REQUEST`, `REPLY`, `CANCEL`), upper case.
    method: String,
    /// `X-WR-CALNAME`, what a feed calls itself.
    name: String,
    /// `COLOR` (RFC 7986) or `X-APPLE-CALENDAR-COLOR`.
    color: String,
    /// How often the feed asks to be read again (`REFRESH-INTERVAL`,
    /// `X-PUBLISHED-TTL`), in seconds.
    refresh: Option<i64>,
    events: Vec<Event>,
}

impl Calendar {
    /// Read a calendar file. Lenient: what it cannot read it skips.
    #[must_use]
    pub fn read(text: &str) -> Calendar {
        let lines = Line::unfold(text);
        let mut calendar = Calendar::default();
        if !Component::is_calendar(&lines) {
            return calendar;
        }
        let (head, components) = Component::all(&lines);
        for line in &head {
            calendar.read_line(&Line::parse(line));
        }
        calendar.events = components
            .iter()
            .filter(|component| *component.name() == "VEVENT")
            .filter_map(|component| Event::read(component.lines()))
            .collect();
        calendar
    }

    fn read_line(&mut self, line: &Line) {
        match line.name().as_str() {
            "METHOD" => self.method = Text::bounded(line.value(), 20).to_ascii_uppercase(),
            "X-WR-CALNAME" | "NAME" => {
                self.name = Text::bounded(&Text::unescape(line.value()), 200);
            }
            "COLOR" | "X-APPLE-CALENDAR-COLOR" => self.color = Text::bounded(line.value(), 40),
            "REFRESH-INTERVAL" | "X-PUBLISHED-TTL" => {
                self.refresh = Duration::seconds(line.value());
            }
            _ => {}
        }
    }

    /// The first lines of every file LosOS Calendar writes.
    pub(super) fn opening() -> Vec<String> {
        [
            "BEGIN:VCALENDAR",
            "VERSION:2.0",
            "PRODID:-//LosOS//LosOS Calendar//EN",
        ]
        .map(str::to_owned)
        .into()
    }
}
