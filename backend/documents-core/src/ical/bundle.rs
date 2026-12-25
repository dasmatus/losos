//! A whole calendar as one file, what a published feed serves.

use super::calendar::Calendar;
use super::component::Component;
use super::line::Line;
use super::text::Text;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

impl Calendar {
    /// Every object's components under one VCALENDAR, each VTIMEZONE once.
    #[must_use]
    pub fn bundle(name: &str, color: &str, objects: &[String]) -> String {
        let name = Text::escape(name);
        let mut out = Calendar::opening();
        out.extend([
            "CALSCALE:GREGORIAN".into(),
            "METHOD:PUBLISH".into(),
            format!("X-WR-CALNAME:{name}"),
            format!("NAME:{name}"),
            "REFRESH-INTERVAL;VALUE=DURATION:PT1H".into(),
            "X-PUBLISHED-TTL:PT1H".into(),
        ]);
        if !color.is_empty() {
            out.push(format!("COLOR:{}", color.trim_start_matches('#')));
            out.push(format!("X-APPLE-CALENDAR-COLOR:{color}"));
        }
        let mut zones_seen = BTreeSet::new();
        let mut body = Vec::new();
        for object in objects {
            let (_, components) = Component::all(&Line::unfold(object));
            for component in components {
                if *component.name() == "VTIMEZONE" {
                    let zone = component.first("TZID").map(|line| line.value().clone());
                    if zone.is_some_and(|zone| zones_seen.insert(zone)) {
                        out.extend(component.lines().iter().cloned());
                    }
                } else {
                    // The owner's reminders are theirs, not the subscribers'.
                    body.extend(component.without_alarms());
                }
            }
        }
        out.extend(body);
        out.push("END:VCALENDAR".into());
        Line::join(&out)
    }
}
