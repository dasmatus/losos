//! The jobs a run has so far, and what a job that needs them is told.

use crate::record::Job;
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde_json::{json, Map, Value};

/// One job of a run, as much of its row as the rules read.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(id, state, payload), build)]
pub struct JobRow<'a> {
    id: i64,
    /// Its id in the workflow; the combinations of a matrix share it.
    key: &'a str,
    state: State,
    continue_on_error: bool,
    outputs: &'a Map<String, Value>,
    payload: &'a Value,
}

impl JobRow<'_> {
    /// Whether it failed in a way that counts against its run.
    #[must_use]
    pub fn broke(&self) -> bool {
        !self.continue_on_error && matches!(self.state, State::Failure | State::Error)
    }
}

/// A run's jobs, beside the ones its workflow names.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub struct RunJobs<'a> {
    /// The ids of the workflow's jobs, in file order.
    wanted: &'a [String],
    rows: Vec<JobRow<'a>>,
}

impl<'a> RunJobs<'a> {
    /// `jobs`, the rows there are of the jobs `wanted` names.
    #[must_use]
    pub fn new(wanted: &'a [String], jobs: &'a [Job]) -> Self {
        let row = |job: &'a Job| JobRow {
            id: job.id(),
            key: job.key(),
            state: *job.state(),
            continue_on_error: job.continue_on_error(),
            outputs: job.outputs(),
            payload: job.payload(),
        };
        Self::of_rows(wanted, jobs.iter().map(row).collect())
    }

    pub(super) fn of_rows(wanted: &'a [String], rows: Vec<JobRow<'a>>) -> Self {
        Self { wanted, rows }
    }
}

impl RunJobs<'_> {
    /// The rows of job `key`, one per combination.
    pub(super) fn of(&self, key: &str) -> Vec<&JobRow<'_>> {
        self.rows.iter().filter(|row| row.key == key).collect()
    }

    pub(super) fn is_planned(&self, key: &str) -> bool {
        self.rows.iter().any(|row| row.key == key)
    }

    /// The `needs` context of a job that needs `names`, and whether one of
    /// them did not succeed. `None` until all of them are over.
    pub(super) fn needs(&self, names: &[String]) -> Option<(Map<String, Value>, bool)> {
        let mut context = Map::new();
        let mut failed = false;
        for name in names {
            let rows = self.of(name);
            if rows.is_empty() || !rows.iter().all(|row| row.state.is_over()) {
                return None;
            }
            let result = Self::result(&rows);
            failed |= result != State::Success;
            let mut outputs = Map::new();
            for row in &rows {
                for (key, value) in row.outputs {
                    outputs.insert(key.clone(), value.clone());
                }
            }
            context.insert(
                name.clone(),
                json!({ "result": result, "outputs": outputs }),
            );
        }
        Some((context, failed))
    }

    /// `needs.<id>.result` over the rows of one job.
    fn result(rows: &[&JobRow<'_>]) -> State {
        if rows.iter().any(|row| row.broke()) {
            State::Failure
        } else if rows.iter().any(|row| row.state == State::Cancelled) {
            State::Cancelled
        } else if rows.iter().all(|row| row.state == State::Skipped) {
            State::Skipped
        } else {
            State::Success
        }
    }
}
