//! What a runner says about a job it took.

use super::Ci;
use crate::ci::db::Job;
use crate::ci::net::Report;
use losos_ci_core::dispatch::{Handover, Placement};
use losos_states::State;
use std::time::Instant;

impl Ci {
    /// The runner's report on a job it took. Returns whether to stop it.
    pub(crate) fn report(&self, kind: &str, id: &str, report: &Report) -> anyhow::Result<bool> {
        match kind {
            "mesh" => self.mesh.update(id, report),
            "box" => {
                let id = Handover::job_id(id).map_err(anyhow::Error::msg)?;
                let Some(job) = self.store.job(id)? else {
                    return Ok(true);
                };
                // The stored job's id: the log's path comes from the
                // database, never from the request.
                self.append_log(job.id(), report.log());
                if self.end_job(&job, report)? {
                    return Ok(false);
                }
                Ok(
                    *job.state() == State::Cancelled
                        || Self::held(&self.cancel).contains(&job.id()),
                )
            }
            _ => anyhow::bail!("unknown job kind {kind}"),
        }
    }

    /// A joined computer's report on a job it took. Returns whether to
    /// stop. A computer reports only on its own jobs, and only while they
    /// run.
    pub(crate) fn report_desktop(
        &self,
        computer: &str,
        id: i64,
        report: &Report,
    ) -> anyhow::Result<bool> {
        let Some(job) = self.store.job(id)? else {
            return Ok(true);
        };
        if *job.placement() != Placement::Desktop(computer).word() {
            anyhow::bail!("job {id} is not {computer}'s");
        }
        if *job.state() != State::Running {
            return Ok(true);
        }
        Self::held(&self.heard).insert(id, Instant::now());
        self.append_log(job.id(), report.log());
        if self.end_job(&job, report)? {
            return Ok(false);
        }
        Ok(Self::held(&self.cancel).contains(&id))
    }

    /// End `job` if `report` says it did, and take its run further. Returns
    /// whether it ended.
    fn end_job(&self, job: &Job, report: &Report) -> anyhow::Result<bool> {
        let Some(state) = report.ended() else {
            return Ok(false);
        };
        self.store.set_job_state(
            job.id(),
            state,
            None,
            report.exit_code(),
            report.outputs().as_ref(),
        )?;
        Self::held(&self.heard).remove(&job.id());
        Self::held(&self.cancel).remove(&job.id());
        if let Err(e) = self.advance(job.run_id()) {
            tracing::warn!(target: "ci", "run {}: {e:#}", job.run_id());
        }
        Ok(true)
    }
}
