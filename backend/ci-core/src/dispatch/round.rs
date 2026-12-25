//! One round of planning: the jobs whose `needs` are met by now.

use super::RunJobs;
use crate::workflow::{Planned, Workflow};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// A run's jobs as they stood when the round began.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Round<'a> {
    workflow: &'a Workflow,
    /// The run's `github` context.
    github: &'a Value,
    jobs: &'a RunJobs<'a>,
}

impl Round<'_> {
    /// The plan for job `key`: `None` when it has one already or still waits
    /// for its needs, else what [`Workflow::plan_job`] says.
    #[must_use]
    pub fn plan(&self, key: &str) -> Option<Result<Option<Vec<Planned>>, String>> {
        if self.jobs.is_planned(key) {
            return None;
        }
        let needs = Workflow::needs_of(self.workflow.job(key));
        let (needs, failed) = self.jobs.needs(&needs)?;
        Some(
            self.workflow
                .plan_job(key, self.github, &needs, failed, false),
        )
    }
}
