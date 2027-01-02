//! What one scan found, brought down to the problems behind it: one crash
//! is written to the journal more than once, and one pause of the box can
//! end several services.

use crate::model::{event_of, Event};
use crate::sender::Sender;
use crate::stall::Stall;
use alloc::vec::Vec;
use losos_report::problem::{Kind, Problem, Rebuild};
use serde_json::Value;

/// A scan's events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found(Vec<Event>);

impl Found {
    /// The problems `entries` name, from the senders that can know.
    #[must_use]
    pub fn among(entries: &[Value]) -> Found {
        let vouched = entries.iter().filter(|entry| Sender::vouches(entry));
        Found(vouched.filter_map(event_of).collect())
    }

    /// Whether `event` is systemd ending a unit that no longer reported in.
    fn hung(event: &Event) -> bool {
        event.problem().kind() == Kind::Failed
            && event.problem().result().as_deref() == Some("watchdog")
    }

    /// Whether `event` only repeats another: the failure after a crash, the
    /// SIGABRT systemd ends a hung unit with, the switch inside a rebuild, or
    /// the kernel's line for a crash systemd reports a moment later.
    fn repeats(&self, event: &Event) -> bool {
        let same_unit = |other: &Event| *other.problem().unit() == *event.problem().unit();
        let crashes = || {
            let units = self.0.iter().filter(|e| e.problem().unit().is_some());
            units.filter(|e| e.problem().kind() == Kind::Crashed)
        };
        match (event.problem().kind(), event.problem().unit()) {
            (Kind::Failed, Some(unit)) if Rebuild::switches_in(unit) => true,
            (Kind::Failed, Some(_)) => {
                matches!(
                    event.problem().result().as_deref(),
                    Some("core-dump" | "signal")
                ) && crashes().any(same_unit)
            }
            (Kind::Crashed, Some(_)) => {
                event.problem().signal().as_deref() == Some("ABRT")
                    && self.0.iter().any(|e| Found::hung(e) && same_unit(e))
            }
            (Kind::Crashed, None) => crashes().any(|e| e.at().abs_diff(event.at()) <= 5),
            _ => false,
        }
    }

    /// The events without the ones that only repeat another.
    #[must_use]
    pub fn distinct(self) -> Found {
        let kept = self.0.iter().filter(|e| !self.repeats(e));
        Found(kept.cloned().collect())
    }

    /// The events with the services `stall` ended put together as one: the
    /// box stood still. A unit that hung at any other time stays its own.
    #[must_use]
    pub fn without(self, stall: Option<Stall>) -> Vec<Event> {
        let Some(stall) = stall else { return self.0 };
        let (ended, mut rest): (Vec<Event>, Vec<Event>) = self
            .0
            .into_iter()
            .partition(|e| Found::hung(e) && stall.covers(e.at()));
        if !ended.is_empty() {
            rest.push(Event::new(
                Problem::build()
                    .kind(Kind::StoodStill)
                    .unit(None)
                    .process(None)
                    .signal(None)
                    .result(None)
                    .done(),
                stall.to(),
                None,
            ));
        }
        rest
    }
}

#[cfg(test)]
mod tests;
