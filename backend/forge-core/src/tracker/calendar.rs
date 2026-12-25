//! Due dates as a calendar: an all-day event per issue, RFC 5545, so a
//! calendar (LosOS Cloud's, a phone's) shows what is due when.

use super::records::Ticket;
use super::{Category, Day};
use alloc::format;
use alloc::string::{String, ToString};
use chrono::{DateTime, Utc};

/// One calendar of issues.
pub struct Calendar<'a> {
    name: &'a str,
    host: &'a str,
    base: &'a str,
    now: DateTime<Utc>,
}

impl<'a> Calendar<'a> {
    /// A calendar called `name`, made at `now`. `host` makes the event ids
    /// unique to the box; `base` is where the pages are.
    #[must_use]
    pub fn new(name: &'a str, host: &'a str, base: &'a str, now: DateTime<Utc>) -> Self {
        Self {
            name,
            host,
            base,
            now,
        }
    }

    fn escape(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for ch in text.chars() {
            match ch {
                '\\' => out.push_str("\\\\"),
                ';' => out.push_str("\\;"),
                ',' => out.push_str("\\,"),
                '\n' => out.push_str("\\n"),
                '\r' => {}
                c => out.push(c),
            }
        }
        out
    }

    /// Lines longer than 75 octets go on in a line that starts with a space.
    fn fold(line: &str, out: &mut String) {
        let mut width = 0;
        for ch in line.chars() {
            let n = ch.len_utf8();
            if width + n > 75 {
                out.push_str("\r\n ");
                width = 1;
            }
            out.push(ch);
            width += n;
        }
        out.push_str("\r\n");
    }

    fn day(day: &str) -> String {
        day.replace('-', "")
    }

    fn next_day(day: &str) -> String {
        Day::after(day, 1).map_or_else(|| Self::day(day), |next| next.format("%Y%m%d").to_string())
    }

    /// The calendar, with an event for each of `tickets` that has a due date.
    #[must_use]
    pub fn of(&self, tickets: &[Ticket]) -> String {
        let mut out = String::new();
        for l in [
            "BEGIN:VCALENDAR",
            "VERSION:2.0",
            "PRODID:-//LosOS//LosOS Repos issues//EN",
            "CALSCALE:GREGORIAN",
        ] {
            Self::fold(l, &mut out);
        }
        Self::fold(
            &format!("X-WR-CALNAME:{}", Self::escape(self.name)),
            &mut out,
        );
        let stamp = self.now.format("%Y%m%dT%H%M%SZ").to_string();
        for ticket in tickets {
            if let Some(due) = ticket.due().as_deref() {
                self.event(ticket, due, &stamp, &mut out);
            }
        }
        Self::fold("END:VCALENDAR", &mut out);
        out
    }

    /// The event of one issue, due on `due`.
    fn event(&self, ticket: &Ticket, due: &str, stamp: &str, out: &mut String) {
        let (host, base) = (self.host, self.base);
        let url = format!("https://{host}{base}/issues/{}", ticket.key());
        let title = format!("{} {}", ticket.key(), ticket.title());
        let description = format!("{}\n\n{url}", ticket.state().name());
        for line in [
            "BEGIN:VEVENT".to_string(),
            format!(
                "UID:{}@{}",
                ticket.key().to_ascii_lowercase(),
                Self::escape(host)
            ),
            format!("DTSTAMP:{stamp}"),
            format!("DTSTART;VALUE=DATE:{}", Self::day(due)),
            format!("DTEND;VALUE=DATE:{}", Self::next_day(due)),
            format!("SUMMARY:{}", Self::escape(&title)),
            format!("URL:{}", Self::escape(&url)),
            format!("DESCRIPTION:{}", Self::escape(&description)),
        ] {
            Self::fold(&line, out);
        }
        if ticket.state().category() == Category::Canceled {
            Self::fold("STATUS:CANCELLED", out);
        }
        Self::fold("END:VEVENT", out);
    }
}

#[cfg(test)]
mod tests;
