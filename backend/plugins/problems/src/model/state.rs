//! The problems the box keeps, and how a scan's findings join them.

use super::{Event, Kept, Stopped, KEEP};
use alloc::{borrow::ToOwned, string::String, vec::Vec};
use losos_report::problem::Kind;
use serde::{Deserialize, Serialize};

/// The file: the problems, and where in the journal the last scan stopped.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(cursor))]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cursor: Option<String>,
    #[serde(default)]
    problems: Vec<Kept>,
}

impl State {
    #[must_use]
    pub fn parse(bytes: Option<&[u8]>) -> State {
        bytes
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Kept> {
        self.problems.iter().find(|p| p.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Kept> {
        self.problems.iter_mut().find(|p| p.id == id)
    }

    /// Joins `events` in, a failed rebuild only when no problem here is its
    /// cause. `stopped_by` names the units that made a rebuild fail. Answers
    /// the ids that are new, as [`State::record`] does.
    pub fn record_all(
        &mut self,
        events: &[Event],
        stopped_by: impl Fn(&Stopped) -> Vec<String>,
    ) -> Vec<String> {
        let (rebuilds, mut own): (Vec<Event>, Vec<Event>) =
            events.iter().cloned().partition(Stopped::is_rebuild);
        let mut new = self.record(&own);
        own.clear();
        for rebuild in rebuilds {
            let blamed =
                Stopped::of(&rebuild).is_some_and(|run| self.blame(&stopped_by(&run), &run));
            if !blamed {
                own.push(rebuild);
            }
        }
        new.extend(self.record(&own));
        new
    }

    /// Notes on the latest problem of each of `units` that it made `run`
    /// fail, which brings a dismissed one back. Answers whether one is kept.
    fn blame(&mut self, units: &[String], run: &Stopped) -> bool {
        let mut blamed = false;
        for unit in units {
            let about = self.problems.iter_mut().filter(|kept| {
                let problem = kept.problem();
                matches!(problem.kind(), Kind::Failed | Kind::Crashed) && problem.is_about(unit)
            });
            if let Some(kept) = about.max_by_key(|kept| kept.last) {
                kept.stopped = Some(run.clone());
                kept.dismissed_at_count = None;
                blamed = true;
            }
        }
        blamed
    }

    /// Joins `events` in. Answers the ids that are new, which the caller
    /// checks against the handbook ([`Kept::documented`]).
    pub fn record(&mut self, events: &[Event]) -> Vec<String> {
        let mut new = Vec::new();
        for e in events {
            let id = e.problem.fingerprint();
            if let Some(kept) = self.get_mut(&id) {
                // A later scan can find one more service the same stall
                // ended: still the one stall.
                if e.problem.kind() == Kind::StoodStill && kept.last == e.at {
                    continue;
                }
                kept.count += 1;
                kept.first = kept.first.min(e.at);
                kept.last = kept.last.max(e.at);
                // The latest instance names it: the page links the unit
                // that is there now.
                if e.problem.unit().is_some() {
                    kept.unit.clone_from(e.problem.unit());
                }
            } else {
                self.problems.push(Kept {
                    id: id.clone(),
                    kind: e.problem.kind().as_str().to_owned(),
                    unit: e.problem.unit().clone(),
                    process: e.problem.process().clone(),
                    signal: e.problem.signal().clone(),
                    result: e.problem.result().clone(),
                    first: e.at,
                    last: e.at,
                    count: 1,
                    dismissed_at_count: None,
                    documented: None,
                    sent: None,
                    stopped: None,
                });
                new.push(id);
            }
        }
        if self.problems.len() > KEEP {
            self.problems.sort_by_key(|p| core::cmp::Reverse(p.last));
            self.problems.truncate(KEEP);
        }
        new
    }
}

#[cfg(test)]
mod tests;
