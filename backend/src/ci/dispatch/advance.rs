//! Taking a run as far as its jobs allow.

use super::Ci;
use crate::ci::workflow::{self, RunInfo};
use losos_ci_core::dispatch::{RunJobs, Standing, StoredEvent};
use losos_states::State;
use serde_json::Value;

impl Ci {
    /// Plan what can be planned, hand mesh jobs to the edge, and close the
    /// run when every job is over.
    pub(crate) fn advance(&self, run_id: i64) -> anyhow::Result<()> {
        let _one = Self::held(&self.advancing);
        let Some(run) = self.store.run(run_id)? else {
            return Ok(());
        };
        if run.state().is_over() {
            return Ok(());
        }
        let wf = workflow::parse(run.workflow_file(), run.workflow_text())
            .map_err(anyhow::Error::msg)?;
        let event: Value = serde_json::from_str(run.event_json())?;
        if StoredEvent::is_pull_request(&event) {
            // Saved before Mesh CI left pull requests to LosOS Repos' checks.
            return self.cancel_run(run_id, "the upgrade: LosOS Repos checks pull requests now");
        }
        let event = StoredEvent::read(&event).ok_or_else(|| anyhow::anyhow!("unreadable event"))?;
        let github = workflow::github_context(
            &RunInfo::build()
                .owner(run.owner())
                .repo(run.repo())
                .run_id(run.id())
                .run_number(run.number())
                .workflow(&wf)
                .event(&event)
                .server_url(&self.server_url)
                .done(),
        );

        while self.plan_round(&run, &wf, &github)? {}

        let jobs = self.store.jobs(run_id)?;
        self.stop_matrix(&jobs, &RunJobs::new(wf.jobs(), &jobs).fail_fast())?;
        let jobs = self.store.jobs(run_id)?;
        match RunJobs::new(wf.jobs(), &jobs).standing(*run.state()) {
            Standing::Ended(state) => {
                self.store.set_run_state(run_id, state, "")?;
                let _ = std::fs::remove_file(self.archive_path(&run));
            }
            Standing::Stuck => {
                let why = "Some jobs could not be planned.";
                self.store.set_run_state(run_id, State::Error, why)?;
            }
            Standing::Started => self.store.set_run_state(run_id, State::Running, "")?,
            Standing::Unchanged => {}
        }
        Ok(())
    }
}
