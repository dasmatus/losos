//! The components of a file at the top level (`VEVENT`, `VTIMEZONE`, …).

use super::line::Line;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// One component: its name in upper case and its lines, `BEGIN` to `END`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(super) struct Component {
    name: String,
    lines: Vec<String>,
}

impl Component {
    /// Whether these are the lines of a calendar.
    pub(super) fn is_calendar(lines: &[String]) -> bool {
        lines
            .first()
            .is_some_and(|line| line.trim().eq_ignore_ascii_case("BEGIN:VCALENDAR"))
    }

    /// The calendar's own lines, and its components.
    pub(super) fn all(lines: &[String]) -> (Vec<String>, Vec<Component>) {
        let mut head = Vec::new();
        let mut out: Vec<Component> = Vec::new();
        let mut depth = 0usize;
        for line in lines {
            let parsed = Line::parse(line);
            match parsed.name().as_str() {
                "BEGIN" => {
                    depth += 1;
                    if depth == 1 {
                        continue;
                    }
                    if depth == 2 {
                        out.push(Component {
                            name: parsed.value().trim().to_ascii_uppercase(),
                            lines: vec![line.clone()],
                        });
                        continue;
                    }
                }
                "END" => {
                    if depth == 1 {
                        depth = 0;
                        continue;
                    }
                    if depth == 2 {
                        if let Some(last) = out.last_mut() {
                            last.lines.push(line.clone());
                        }
                        depth -= 1;
                        continue;
                    }
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
            if depth >= 2 {
                if let Some(last) = out.last_mut() {
                    last.lines.push(line.clone());
                }
            } else if depth == 1 {
                head.push(line.clone());
            }
        }
        (head, out)
    }

    /// The first line called `name`, at any depth.
    pub(super) fn first(&self, name: &str) -> Option<Line> {
        self.lines
            .iter()
            .map(|line| Line::parse(line))
            .find(|line| *line.name() == name)
    }

    /// Whether this changes one occurrence of a repeat.
    pub(super) fn is_instance(&self) -> bool {
        self.first("RECURRENCE-ID").is_some()
    }

    /// The lines without the owner's reminders.
    pub(super) fn without_alarms(&self) -> Vec<String> {
        let mut out = Vec::with_capacity(self.lines.len());
        let mut depth = 0usize;
        let mut skip = false;
        for line in &self.lines {
            let parsed = Line::parse(line);
            match parsed.name().as_str() {
                "BEGIN" => {
                    depth += 1;
                    if depth == 2 && parsed.says("VALARM") {
                        skip = true;
                    }
                }
                "END" => {
                    let was = skip;
                    if depth == 2 {
                        skip = false;
                    }
                    depth = depth.saturating_sub(1);
                    if was {
                        continue;
                    }
                }
                _ => {}
            }
            if !skip {
                out.push(line.clone());
            }
        }
        out
    }
}
