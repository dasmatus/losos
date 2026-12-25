//! A run's jobs as `losos_ci_core::dispatch` reads them.

use super::super::db::Job;
use super::super::workflow::Workflow;
use super::Ci;
use losos_ci_core::dispatch::{JobRow, RunJobs};

impl Ci {
    /// The jobs `wf` names, with the rows there are of them.
    pub(super) fn run_jobs<'a>(wf: &'a Workflow, jobs: &'a [Job]) -> RunJobs<'a> {
        RunJobs {
            wanted: &wf.jobs,
            rows: jobs
                .iter()
                .map(|job| JobRow {
                    id: job.id,
                    key: &job.job_key,
                    state: job.state,
                    continue_on_error: job.continue_on_error,
                    outputs: &job.outputs,
                    payload: &job.payload,
                })
                .collect(),
        }
    }
}
