//! Where a run stands, and which jobs `fail-fast` ends.

use super::{JobRow, RunJobs};
use crate::expr::Loose;
use alloc::vec::Vec;
use losos_states::State;

/// What a look at a run's jobs says about the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Every job is planned and over: the run's own end.
    Ended(State),
    /// Nothing runs and nothing more can be planned: a cycle the parser
    /// would have refused, or a need that names nothing.
    Stuck,
    /// Its first job is running.
    Started,
    /// As it was.
    Unchanged,
}

impl RunJobs<'_> {
    /// Where the run stands, itself in the state `run`.
    #[must_use]
    pub fn standing(&self, run: State) -> Standing {
        let all_planned = self.wanted().iter().all(|key| self.is_planned(key));
        let all_done = self.rows().iter().all(|row| row.state().is_over());
        if all_planned && all_done {
            Standing::Ended(self.end())
        } else if all_done && !self.rows().is_empty() {
            Standing::Stuck
        } else if run == State::Queued
            && self.rows().iter().any(|row| *row.state() == State::Running)
        {
            Standing::Started
        } else {
            Standing::Unchanged
        }
    }

    /// A failure outweighs a cancelled job; skipped ones count as passed.
    fn end(&self) -> State {
        if self.rows().iter().any(JobRow::broke) {
            State::Failure
        } else if self
            .rows()
            .iter()
            .any(|row| *row.state() == State::Cancelled)
        {
            State::Cancelled
        } else {
            State::Success
        }
    }

    /// GitHub's `fail-fast` (on unless the strategy says otherwise): the
    /// jobs still to finish of each matrix with a failed combination.
    #[must_use]
    pub fn fail_fast(&self) -> Vec<i64> {
        let mut ids = Vec::new();
        for key in self.wanted() {
            let rows = self.of(key);
            let [first, _, ..] = rows.as_slice() else {
                continue;
            };
            let fail_fast = first
                .payload()
                .pointer("/contexts/strategy/fail-fast")
                .is_none_or(Loose::truthy);
            if fail_fast && rows.iter().any(|row| row.broke()) {
                let open = rows.iter().filter(|row| !row.state().is_over());
                ids.extend(open.map(|row| row.id()));
            }
        }
        ids
    }
}
