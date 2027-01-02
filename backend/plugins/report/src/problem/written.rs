//! The report of a problem, as its reader and GitHub get it.

use super::{Evidence, Problem, RebuildLog};
use crate::{Limit, LogLines, Report, ReportText, Source, System};
use alloc::{borrow::ToOwned, format, string::String, vec::Vec};

impl Problem {
    /// The report for this problem on `system`, from `evidence`, with
    /// `private` (the box's name, the people on it) taken out.
    #[must_use]
    pub fn report(&self, system: &System, evidence: &Evidence, private: &[String]) -> Report {
        let fingerprint = self.fingerprint();
        // The box's name and its people come out of what the box said (the
        // sentence, the unit, the program and their logs), not out of this
        // text around it: a box named `box` keeps "a LosOS box". Addresses
        // and the like come out of everything, at the end.
        let private_out = |t: &str| t.redacted(private);
        let mut body = format!("{}\n\n", private_out(&self.sentence()));
        body.push_str(&evidence.times());
        if let Some(log) = evidence.rebuild() {
            body.push_str(&RebuildLog::sentence(&private_out(log.unit())));
        }
        let unit = self.unit.as_deref().map(private_out);
        body.push_str(&system.table(&[
            ("Unit", unit.as_deref().unwrap_or("")),
            (
                "Program",
                &private_out(self.process.as_deref().unwrap_or("")),
            ),
        ]));
        body.push_str(&self.logs(
            evidence,
            private,
            Limit::Body.chars().saturating_sub(body.len() + 600),
        ));
        body.push_str(&Source::Box.footer(&fingerprint, "problem"));
        Report {
            title: self.title().redacted(private),
            body: body.redacted(&[]),
            fingerprint,
        }
    }

    /// The unit's state, the rebuild it stopped and its journal, folded, in
    /// at most `room` characters.
    fn logs(&self, evidence: &Evidence, private: &[String], room: usize) -> String {
        let lines = |ls: &[String]| ls.iter().map(|l| l.redacted(private)).collect::<Vec<_>>();
        let unit = self.unit.as_deref().map(|u| u.redacted(private));
        let mut state = String::new();
        if !evidence.state().is_empty() {
            let title = format!("State of {}", unit.as_deref().unwrap_or("the unit"));
            state = lines(evidence.state()).details(&title, room / 4);
        }
        let mut rebuild = String::new();
        if let Some(log) = evidence.rebuild() {
            let told = log.switch();
            let title = format!("What {} printed ({})", log.unit(), told.counted());
            rebuild = lines(told).details(&title.redacted(private), room / 4);
        }
        let from = unit.unwrap_or_else(|| "the kernel".to_owned());
        let counted = evidence.journal().counted();
        let journal = lines(evidence.journal()).details(
            &format!("Journal of {from} around it ({counted})"),
            room.saturating_sub(state.len() + rebuild.len()),
        );
        state + &journal + &rebuild
    }
}
