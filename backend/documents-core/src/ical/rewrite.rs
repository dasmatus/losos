//! An event edited on the page, written over the object a client stored.

use super::component::Component;
use super::event::Event;
use super::fields::Fields;
use super::line::Line;
use super::own_lines::OwnLines;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

impl Fields {
    /// `old` with its main event's own lines replaced by these, and all else
    /// a client wrote kept: other properties, time zones, and changed
    /// instances of a repeat (dropped when it no longer repeats).
    /// # Errors
    /// When `old` has no event, or with a sentence on the wrong field.
    pub fn rewrite(&self, old: &str, now: i64) -> Result<String, String> {
        let (head, components) = Component::all(&Line::unfold(old));
        let main = components
            .iter()
            .position(|component| *component.name() == "VEVENT" && !component.is_instance())
            .ok_or("the object has no event")?;
        let before = Event::read(components[main].lines()).ok_or("the event has no start")?;
        let mut out = vec!["BEGIN:VCALENDAR".to_owned()];
        out.extend(
            head.into_iter()
                .filter(|line| *Line::parse(line).name() != "METHOD"),
        );
        for (i, component) in components.iter().enumerate() {
            if i == main {
                out.extend(self.edited(component, &before, now)?);
            } else if self.repeat().is_some() || self.keep_repeat() || !component.is_instance() {
                out.extend(component.lines().iter().cloned());
            }
        }
        out.push("END:VCALENDAR".into());
        Ok(Line::join(&out))
    }

    /// The main event again, with the page's lines.
    fn edited(
        &self,
        component: &Component,
        before: &Event,
        now: i64,
    ) -> Result<Vec<String>, String> {
        // The EXDATEs stay with the repeat while it starts at the same time.
        let same_start = self
            .times()
            .is_ok_and(|(start, _)| start == *before.start());
        let exdates: Vec<String> = component
            .lines()
            .iter()
            .filter(|line| same_start && *Line::parse(line).name() == "EXDATE")
            .cloned()
            .collect();
        let mut out = vec!["BEGIN:VEVENT".to_owned()];
        out.extend(
            OwnLines::build()
                .uid(before.uid())
                .sequence(before.sequence() + 1)
                .now(now)
                .answered(before.attendees())
                .exdates(&exdates)
                .done()
                .of(self)?,
        );
        out.extend(self.kept(component));
        out.push("END:VEVENT".into());
        Ok(out)
    }

    /// The lines of the event that are not the page's to replace.
    fn kept(&self, component: &Component) -> Vec<String> {
        let mut kept = Vec::new();
        let mut depth = 0usize;
        let mut in_alarm = false;
        let keeps_repeat = self.repeat().is_none() && self.keep_repeat();
        for line in component.lines() {
            let parsed = Line::parse(line);
            match parsed.name().as_str() {
                "BEGIN" => {
                    depth += 1;
                    if depth == 2 && parsed.says("VALARM") {
                        in_alarm = true;
                    }
                    if depth == 1 {
                        continue;
                    }
                }
                "END" => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        continue;
                    }
                    if in_alarm && depth == 1 {
                        in_alarm = false;
                        continue;
                    }
                }
                _ => {}
            }
            let repeat = keeps_repeat && matches!(parsed.name().as_str(), "RRULE" | "EXDATE");
            let replaced = depth == 1 && OwnLines::has(parsed.name()) && !repeat;
            if !in_alarm && !replaced {
                kept.push(line.clone());
            }
        }
        kept
    }
}
