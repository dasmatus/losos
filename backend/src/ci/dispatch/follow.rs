//! Following the jobs: the edge's word on its own, then every active run.

use super::Ci;
use crate::ci::db::Job;
use crate::ci::net::EdgeJob;
use losos_states::State;

impl Ci {
    /// One pass: the edge's word on every mesh job, then every active run
    /// advanced. Called every few seconds by the daemon.
    pub(crate) fn tick(&self) -> anyhow::Result<()> {
        let _one = Self::held(&self.ticking);
        let open = self.store.open_mesh_jobs()?;
        if !open.is_empty() && self.mesh.reachable() {
            let wanted: Vec<(String, i64)> = open
                .iter()
                .filter_map(|job| job.edge_id().clone().map(|edge| (edge, job.log_len())))
                .collect();
            match self.mesh.jobs(&wanted) {
                Ok(views) => {
                    for view in views {
                        let job = open
                            .iter()
                            .find(|job| job.edge_id().as_deref() == Some(view.id()));
                        if let Some(job) = job {
                            self.apply_edge_view(job, &view)?;
                        }
                    }
                }
                Err(e) => tracing::warn!(target: "ci", "asking the edge about jobs: {e:#}"),
            }
        }
        self.expire_desktop_jobs()?;
        for run in self.store.active_runs()? {
            if let Err(e) = self.advance(run.id()) {
                tracing::warn!(target: "ci", "run {}: {e:#}", run.id());
                self.store
                    .set_run_state(run.id(), State::Error, &format!("{e:#}"))?;
            }
        }
        Ok(())
    }

    fn apply_edge_view(&self, job: &Job, view: &EdgeJob) -> anyhow::Result<()> {
        self.append_log(job.id(), view.log());
        if view.log_len() > job.log_len() {
            self.store.set_log_len(job.id(), view.log_len())?;
        }
        if *view.state() == State::Lost {
            self.append_log(job.id(), "\nThe edge no longer knows this job.\n");
        }
        let Some(state) = view.job_state() else {
            return Ok(());
        };
        if state.is_over() && !job.state().is_over() {
            self.collect_artifacts(job);
        }
        if state != *job.state() || view.moved_from(job.runner()) {
            self.store.set_job_state(
                job.id(),
                state,
                view.runner().as_deref(),
                view.exit_code(),
                view.outputs().as_ref(),
            )?;
        }
        Ok(())
    }
}
