//! How a build ends: the best answer kept, or why there is none.

use super::super::{judge, lock, now, Build, Fault, Kept, Status};
use super::Run;

impl Run<'_> {
    /// Record how the build ended.
    pub(super) fn finish(&self, kept: Option<Kept>, failure: Option<anyhow::Error>) {
        let mut inner = lock(self.shared);
        inner.running = None;
        inner.report = None;
        let Some(build) = inner.builds.iter_mut().find(|b| b.id == self.id) else {
            return;
        };
        build.trial = None;
        if build.status == Status::Stopped {
            return;
        }
        build.finished_at = Some(now());
        build.fixing = false;
        match (kept, failure) {
            (Some(kept), _) => self.keep(build, kept),
            (None, Some(e)) => {
                tracing::warn!(error = ?e, "a build failed");
                build.status = Status::Failed;
                // Ollama says "model requires more system memory (…) than is
                // available (…)" when the box has too little free.
                build.fault = Some(if format!("{e:#}").contains("memory") {
                    Fault::Memory
                } else {
                    Fault::Upstream
                });
            }
            (None, None) => {
                build.status = Status::Failed;
                build.fault = Some(Fault::Upstream);
            }
        }
    }

    /// Put the best answer on the build.
    fn keep(&self, build: &mut Build, kept: Kept) {
        let Kept {
            answer,
            made,
            findings,
        } = kept;
        let (parsed, _) = judge(self.req.kind, &answer);
        build.at_limit = answer.at_limit || answer.looped;
        build.notes.clone_from(&parsed.summary);
        build.name.clone_from(&parsed.name);
        match made {
            Ok(work) => {
                if !findings.is_empty() {
                    tracing::info!(problems = ?findings, "a build kept work with mistakes");
                }
                build.status = Status::Done;
                build.files = Some(work.files);
                build.code = work.code;
                build.problems = findings;
            }
            Err(fault) => {
                tracing::info!(?fault, "a build made nothing");
                build.status = Status::Failed;
                build.fault = Some(fault);
                build.code = None;
            }
        }
    }
}
