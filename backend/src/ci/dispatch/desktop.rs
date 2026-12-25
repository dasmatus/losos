//! Jobs of joined LosOS Desktop computers that never came or went quiet.

use super::Ci;
use crate::ci::db::Store;
use losos_ci_core::dispatch::{DesktopWait, Placement};
use losos_states::State;
use std::time::Instant;

impl Ci {
    /// A desktop job whose computer never asked for it in a day, or went
    /// quiet while running it, ends as an error rather than holding its run
    /// open.
    pub(super) fn expire_desktop_jobs(&self) -> anyhow::Result<()> {
        let now = Store::now();
        for run in self.store.active_runs()? {
            for job in self.store.jobs(run.id())? {
                let Some(Placement::Desktop(computer)) = Placement::read(job.placement()) else {
                    continue;
                };
                let wait = DesktopWait::new(computer);
                let why = match job.state() {
                    State::Queued => wait.unasked(now - job.created()),
                    State::Running => self.silent(job.id(), wait),
                    _ => None,
                };
                let Some(why) = why else {
                    continue;
                };
                self.append_log(job.id(), &format!("\n{why}\n"));
                self.store
                    .set_job_state(job.id(), State::Error, None, None, None)?;
            }
        }
        Ok(())
    }

    /// Why a running job is given up. One nobody reported on since this
    /// service started counts from the first look at it.
    fn silent(&self, job: i64, wait: DesktopWait<'_>) -> Option<String> {
        let mut heard = Self::held(&self.heard);
        let last = *heard.entry(job).or_insert_with(Instant::now);
        let why = wait.silent(last.elapsed())?;
        heard.remove(&job);
        Some(why)
    }
}
