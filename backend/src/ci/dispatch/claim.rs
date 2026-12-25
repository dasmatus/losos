//! Work for this box's runner and for joined LosOS Desktop computers.

use super::Ci;
use crate::ci::db::{Job, Run};
use crate::ci::net::Claimed;
use losos_ci_core::dispatch::{Handover, Placement};
use serde_json::Value;
use std::time::{Duration, Instant};

/// A job for this box's runner, from this box's own queue or the edge's.
#[derive(Debug, Clone)]
pub struct Work {
    /// `box`: this box's queue, `id` is the job's row. `mesh`: the edge's,
    /// `id` is the edge's job id.
    pub kind: &'static str,
    pub id: String,
    /// The box the job came from.
    pub origin: String,
    pub name: String,
    pub payload: Value,
    pub timeout_secs: u32,
    pub archive: Vec<u8>,
}

impl Ci {
    /// Work for the runner: this box's queue first, then the edge's, for up
    /// to `wait_secs`.
    pub(crate) fn claim(&self, wait_secs: u32) -> anyhow::Result<Option<Work>> {
        let deadline = Instant::now() + Duration::from_secs(wait_secs.into());
        loop {
            if let Some(job) = self.store.take_box_job(&self.box_id)? {
                let run = self.run_of(&job)?;
                let archive = std::fs::read(self.archive_path(&run)).unwrap_or_default();
                let archive = self.job_archive(&run, job.id, archive);
                self.append_log(job.id, &format!("Taken by this box ({}).\n", self.box_id));
                return Ok(Some(self.own_work("box", job, &run, archive)));
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if self.mesh.reachable() {
                let wait = left.as_secs().min(5) as u32;
                match self.mesh.claim(self.lending_now(), wait) {
                    Ok(Some(Claimed {
                        id,
                        origin,
                        job,
                        archive,
                    })) => {
                        return Ok(Some(Work {
                            kind: "mesh",
                            id,
                            origin,
                            name: job.name,
                            payload: job.payload,
                            timeout_secs: job.timeout_secs,
                            archive,
                        }))
                    }
                    Ok(None) => {}
                    Err(e) => {
                        tracing::warn!(target: "ci", "claiming from the edge: {e:#}");
                        std::thread::sleep(Duration::from_secs(1).min(left));
                    }
                }
            } else {
                std::thread::sleep(Duration::from_secs(1).min(left));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
        }
    }

    /// Work for the joined computer `computer`, as lososd relays its ask
    /// (`/api/directory/jobs/claim`), for up to `wait_secs`. The payload is
    /// the computer's alone: its steps are fixed actions, filled in.
    pub(crate) fn claim_desktop(
        &self,
        computer: &str,
        wait_secs: u32,
    ) -> anyhow::Result<Option<Work>> {
        let placement = Placement::Desktop(computer).word();
        let deadline = Instant::now() + Duration::from_secs(wait_secs.into());
        loop {
            if let Some(job) = self.store.take_placed_job(&placement, computer)? {
                let run = self.run_of(&job)?;
                Self::held(&self.heard).insert(job.id, Instant::now());
                self.append_log(job.id, &format!("Taken by {computer}.\n"));
                return Ok(Some(self.own_work("desktop", job, &run, Vec::new())));
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            std::thread::sleep(Duration::from_secs(1).min(left));
        }
    }

    fn run_of(&self, job: &Job) -> anyhow::Result<Run> {
        self.store
            .run(job.run_id)?
            .ok_or_else(|| anyhow::anyhow!("job {} has no run", job.id))
    }

    /// A job of this box's own run, for whoever took it.
    fn own_work(&self, kind: &'static str, job: Job, run: &Run, archive: Vec<u8>) -> Work {
        Work {
            kind,
            id: job.id.to_string(),
            origin: self.box_id.clone(),
            name: Handover::title(&run.workflow_name, &job.name),
            timeout_secs: Handover::seconds(&job.payload),
            payload: job.payload,
            archive,
        }
    }
}
