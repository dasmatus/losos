//! Handing a job to the edge.

use super::Ci;
use crate::ci::db::Run;
use crate::ci::net::EdgeSpec;
use crate::ci::workflow::Planned;
use losos_ci_core::dispatch::{Handover, Placement};
use losos_states::State;

impl Ci {
    /// Hand a job to the edge. When the edge does not take it, it runs on
    /// this box instead.
    pub(super) fn submit(&self, run: &Run, job: i64, planned: &Planned) {
        let archive = match std::fs::read(self.archive_path(run)) {
            Ok(archive) => archive,
            Err(e) => {
                let _ = self
                    .store
                    .set_job_state(job, State::Error, None, None, None);
                self.append_log(job, &format!("The commit's files are gone: {e}\n"));
                return;
            }
        };
        let archive = self.job_archive(run, job, archive);
        let spec = EdgeSpec::build()
            .name(Handover::edge_title(run.workflow_name(), planned.name()))
            .payload(planned.payload().clone())
            .timeout_secs(Handover::edge_seconds(planned.timeout_minutes()))
            .repo(format!("{}/{}", run.owner(), run.repo()))
            .commit(run.sha().clone())
            .done();
        match self.mesh.submit(&spec, &archive) {
            Ok(edge_id) => {
                let _ = self.store.set_job_edge_id(job, &edge_id);
                self.append_log(job, "Queued on the mesh; waiting for a box to take it.\n");
            }
            Err(e) => {
                let _ = self.store.set_placement(job, &Placement::Here.word());
                self.append_log(
                    job,
                    &format!("The mesh did not take the job ({e:#}); it runs on this box.\n"),
                );
            }
        }
    }
}
