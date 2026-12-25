//! Everything moderation keeps, as one JSON document, and each change to it.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{Act, Filed, Holds, Lifted, Limit, NewReport, Refused, Report, State};

/// The document of `moderation.json`.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Document {
    #[serde(default)]
    people: BTreeMap<String, Holds>,
    #[serde(default)]
    reports: Vec<Report>,
    #[serde(default)]
    next: u64,
    /// Mail ids held in each person's Quarantine folder.
    #[serde(default)]
    held: BTreeMap<String, Vec<String>>,
}

impl Document {
    /// File a report of `by`'s.
    ///
    /// # Errors
    /// When they, or everyone together, have too many waiting.
    pub fn file(&mut self, by: &str, new: NewReport, now: u64) -> Result<Filed, Refused> {
        let open = |report: &&Report| *report.by() == by && report.state() == State::Open;
        if self.reports.iter().filter(open).count() >= Limit::OpenPerReporter.value() {
            return Err(Refused::new(
                429,
                "you have many reports waiting; the moderators will get to them",
            ));
        }
        // An exact repeat is the same report.
        let mut theirs = self.reports.iter().filter(open);
        if let Some(same) = theirs
            .find(|report| report.app() == new.app() && *report.reference() == *new.reference())
        {
            return Ok(Filed::Repeat(same.id().clone()));
        }
        if self.reports.len() >= Limit::Reports.value() {
            let closed = self
                .reports
                .iter()
                .position(|report| report.state() != State::Open);
            let Some(closed) = closed else {
                return Err(Refused::new(
                    429,
                    "the moderators have too many reports waiting",
                ));
            };
            self.reports.remove(closed);
        }
        self.next += 1;
        let report = Report::build()
            .id(format!("r{}", self.next))
            .at(now)
            .by(by.to_string())
            .app(new.app())
            .about(new.about().clone())
            .reference(new.reference().clone())
            .reason(new.reason())
            .note(new.into_note())
            .state(State::Open)
            .handled_by(None)
            .handled_at(None)
            .done();
        let filed = Filed::New {
            id: report.id().clone(),
            words: report.words(),
        };
        self.reports.push(report);
        Ok(filed)
    }

    /// Every report, in queue order.
    #[must_use]
    pub fn into_queue(self) -> Vec<Report> {
        let mut all = self.reports;
        Report::queue_order(&mut all);
        all
    }

    /// One report.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&Report> {
        self.reports.iter().find(|report| *report.id() == id)
    }

    /// Record what the moderator `by` did with report `id`, and return it.
    ///
    /// # Errors
    /// When there is no such report, or that may not be done to it.
    pub fn settle(&mut self, id: &str, act: Act, by: &str, now: u64) -> Result<Report, Refused> {
        let Some(report) = self.reports.iter_mut().find(|report| *report.id() == id) else {
            return Err(Refused::new(404, "no such report"));
        };
        act.check(report)?;
        report.set_state(act.leaves());
        report.set_handled_by(Some(by.to_string()));
        report.set_handled_at(Some(now));
        Ok(report.clone())
    }

    /// What holds everyone, ended holds included until [`Document::lift_due`]
    /// clears them.
    #[must_use]
    pub fn into_holds(self) -> BTreeMap<String, Holds> {
        self.people
    }

    /// Change what holds `name`; someone nothing holds is not kept.
    pub fn hold(&mut self, name: &str, change: impl FnOnce(&mut Holds)) {
        let holds = self.people.entry(name.to_string()).or_default();
        change(holds);
        if holds.is_empty() {
            self.people.remove(name);
        }
    }

    /// End the holds whose time has come: mutes are dropped, and each
    /// suspension that ended is handed to `enable` and dropped once it says
    /// the account is open again.
    pub fn lift_due(&mut self, now: u64, mut enable: impl FnMut(&str) -> bool) -> Lifted {
        let mut lifted = Lifted::default();
        for (name, holds) in &mut self.people {
            if holds.muted().as_ref().is_some_and(|mute| !mute.live(now)) {
                holds.set_muted(None);
                lifted.unmuted_mut().push(name.clone());
            }
            let ended = holds
                .suspended()
                .as_ref()
                .is_some_and(|hold| !hold.live(now));
            if ended && enable(name) {
                holds.set_suspended(None);
                lifted.back_mut().push(name.clone());
            }
        }
        self.people.retain(|_, holds| !holds.is_empty());
        lifted
    }

    /// Whether mail `id` of `name`'s is held.
    #[must_use]
    pub fn is_held(&self, name: &str, id: &str) -> bool {
        let theirs = self.held.get(name);
        theirs.is_some_and(|ids| ids.iter().any(|held| held == id))
    }

    /// Mark mail `id` of `name`'s held, or let it go.
    pub fn hold_mail(&mut self, name: &str, id: &str, held: bool) {
        let ids = self.held.entry(name.to_string()).or_default();
        ids.retain(|kept| kept != id);
        if held {
            ids.push(id.to_string());
        }
        if ids.is_empty() {
            self.held.remove(name);
        }
    }

    /// Forget what holds a removed person and their held mail, and say
    /// whether there was any. Reports they made or are the subject of stay.
    pub fn forget(&mut self, name: &str) -> bool {
        self.people.remove(name).is_some() | self.held.remove(name).is_some()
    }
}

#[cfg(test)]
mod tests;
