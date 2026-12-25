//! The dispatcher's part in build outputs: artifacts kept from this box's
//! runner and fetched home from the edge, listed for the run's page, and
//! handed to the run's later jobs inside their archive.

use super::super::artifacts::{Artifact, Bundle, Store as Artifacts};
use super::super::db::{Job, Run};
use super::Ci;

impl Ci {
    /// The run's artifact store, beside the logs.
    pub fn artifacts(&self) -> Artifacts {
        Artifacts::new(&self.dir)
    }

    /// Every artifact a run keeps.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn run_artifacts(&self, run: i64) -> anyhow::Result<Vec<Artifact>> {
        let jobs: Vec<i64> = self.store.jobs(run)?.iter().map(Job::id).collect();
        Ok(self.artifacts().list(&jobs))
    }

    /// An artifact this box's runner made, for a job of `kind` (`box`: a
    /// job of this box's own runs; `mesh`: a job taken from the edge, which
    /// the artifact goes back to).
    /// # Errors
    /// When reading or writing the files fails.
    pub fn keep_artifact(
        &self,
        kind: &str,
        id: &str,
        name: &str,
        data: &[u8],
    ) -> anyhow::Result<()> {
        match kind {
            "box" => {
                let job_id: i64 = id.parse()?;
                let job = self
                    .store
                    .job(job_id)?
                    .ok_or_else(|| anyhow::anyhow!("there is no job {id}"))?;
                let taken = self.run_artifacts(job.run_id())?;
                self.artifacts().put(job_id, name, data, &taken)?;
                self.append_log(
                    job_id,
                    &format!("Kept the artifact {name} ({} bytes).\n", data.len()),
                );
                Ok(())
            }
            "mesh" => self.mesh.put_artifact(id, name, data),
            _ => anyhow::bail!("a company computer keeps no artifacts"),
        }
    }

    /// Bring a finished mesh job's artifacts home from the edge.
    pub(super) fn collect_artifacts(&self, job: &Job) {
        let Some(edge_id) = job.edge_id().as_deref() else {
            return;
        };
        let names = match self.mesh.artifact_names(edge_id) {
            Ok(names) => names,
            Err(e) => {
                self.append_log(
                    job.id(),
                    &format!("The edge did not list the artifacts: {e:#}\n"),
                );
                return;
            }
        };
        for name in names {
            let kept = self.mesh.take_artifact(edge_id, &name).and_then(|data| {
                let taken = self.run_artifacts(job.run_id())?;
                self.artifacts().put(job.id(), &name, &data, &taken)?;
                Ok(data.len())
            });
            let line = match kept {
                Ok(size) => format!("Kept the artifact {name} ({size} bytes).\n"),
                Err(e) => format!("The artifact {name} was not kept: {e:#}\n"),
            };
            self.append_log(job.id(), &line);
        }
    }

    /// The commit's archive for one job of `run`, with the run's artifacts
    /// so far appended for `actions/download-artifact`.
    pub(super) fn job_archive(&self, run: &Run, job: i64, archive: Vec<u8>) -> Vec<u8> {
        let kept = self.run_artifacts(run.id()).unwrap_or_default();
        if kept.is_empty() {
            return archive;
        }
        let (bundled, left_out) = Bundle::append(&self.artifacts(), &archive, &kept);
        for name in left_out {
            self.append_log(
                job,
                &format!("The artifact {name} does not fit in the job's archive; it is not downloadable here.\n"),
            );
        }
        bundled
    }
}
