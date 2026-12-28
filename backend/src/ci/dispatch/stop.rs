//! Stopping a run, and the rest of a matrix that failed.

use super::Ci;
use crate::ci::db::Job;
use losos_ci_core::dispatch::Stop;
use losos_states::State;

impl Ci {
    /// Stop a run: queued jobs end, running ones are asked to stop.
    pub(crate) fn cancel_run(&self, id: i64, by: &str) -> anyhow::Result<()> {
        let Some(run) = self.store.run(id)? else {
            anyhow::bail!("there is no run {id}");
        };
        if run.state().is_over() {
            return Ok(());
        }
        for job in self.store.jobs(id)? {
            if job.state().is_over() {
                continue;
            }
            self.stop_job(&job, |edge, why| {
                tracing::warn!(target: "ci", "cancelling {edge} on the edge: {why:#}");
            })?;
            self.append_log(job.id(), &format!("\nCancelled by {by}.\n"));
        }
        self.store
            .set_run_state(id, State::Cancelled, &format!("Cancelled by {by}."))?;
        Ok(())
    }

    /// Stop `ids` of `jobs`, whose matrix failed (`fail-fast`).
    pub(super) fn stop_matrix(&self, jobs: &[Job], ids: &[i64]) -> anyhow::Result<()> {
        for id in ids {
            let Some(job) = jobs.iter().find(|job| job.id() == *id) else {
                continue;
            };
            self.stop_job(job, |_, _| ())?;
            self.append_log(
                job.id(),
                "\nCancelled: another job of the matrix failed (fail-fast).\n",
            );
        }
        Ok(())
    }

    /// Stop one job that is not over; `refused` hears when the edge did not
    /// take it.
    fn stop_job(&self, job: &Job, refused: impl Fn(&str, &anyhow::Error)) -> anyhow::Result<()> {
        let stop = Stop::of(job.placement(), *job.state());
        if stop == Stop::Ask {
            Self::held(&self.cancel).insert(job.id());
            return Ok(());
        }
        if let (Stop::Edge, Some(edge)) = (stop, job.edge_id()) {
            if let Err(why) = self.mesh.cancel(edge) {
                refused(edge, &why);
            }
        }
        self.store
            .set_job_state(job.id(), State::Cancelled, None, None, None)
    }
}
