//! After a restart, and once in a while.

use super::{Cap, Ci};
use crate::ci::db::Store;
use losos_ci_core::dispatch::Placement;
use losos_states::State;

impl Ci {
    /// After a restart: a box job the runner had is lost with the runner,
    /// so it ends as an error rather than reading `running` forever.
    pub(crate) fn recover(&self) -> anyhow::Result<()> {
        for run in self.store.active_runs()? {
            for job in self.store.jobs(run.id())? {
                let ours = Placement::read(job.placement()).is_some_and(Placement::reports_here);
                if ours && *job.state() == State::Running {
                    self.append_log(job.id(), "\nThis box restarted while the job ran.\n");
                    self.store
                        .set_job_state(job.id(), State::Error, None, None, None)?;
                }
            }
        }
        Ok(())
    }

    /// Housekeeping: old runs and their logs go.
    pub(crate) fn sweep(&self) -> anyhow::Result<()> {
        for job in self
            .store
            .forget_before(Cap::runs_kept_since(Store::now()))?
        {
            let _ = std::fs::remove_file(self.log_path(job));
            self.artifacts().forget(job);
        }
        Ok(())
    }
}
