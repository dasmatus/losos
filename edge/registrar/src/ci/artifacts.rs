//! A job's build outputs on their way home. The box that ran a mesh job
//! hands its `actions/upload-artifact` files here as it goes (`put`); the
//! box that sent the job lists and takes them once the job is over
//! (`names`, `take`), and each goes from the edge as it is taken. They live in `artifacts/<job>/` beside the archives
//! and are forgotten with the job.

use std::collections::HashMap;
use std::path::PathBuf;

use super::{Ci, CiError, Job, JobState};

/// The bounds the edge keeps artifacts to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactLimit {
    /// One artifact, gzipped, in bytes.
    Bytes = 24 * 1024 * 1024,
    /// Artifacts one job may hand over.
    PerJob = 16,
    /// Every artifact the edge holds at once, in MiB.
    TotalMib = 1024,
    /// The longest name.
    NameLen = 100,
}

impl ArtifactLimit {
    #[must_use]
    pub fn get(self) -> usize {
        self as usize
    }
}

impl Ci {
    /// Where a job's artifacts wait.
    pub(super) fn artifacts_dir(&self, id: &str) -> PathBuf {
        self.dir.join("artifacts").join(id)
    }

    fn artifact_name_ok(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= ArtifactLimit::NameLen.get()
            && !name.starts_with('.')
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    }

    /// Bytes every waiting artifact takes.
    async fn artifacts_held(&self) -> u64 {
        let mut total = 0;
        let Ok(mut jobs) = tokio::fs::read_dir(self.dir.join("artifacts")).await else {
            return 0;
        };
        while let Ok(Some(job)) = jobs.next_entry().await {
            let Ok(mut files) = tokio::fs::read_dir(job.path()).await else {
                continue;
            };
            while let Ok(Some(f)) = files.next_entry().await {
                total += f.metadata().await.map_or(0, |m| m.len());
            }
        }
        total
    }

    /// Keep `data` as `name` for job `id`, which `runner` runs now.
    ///
    /// # Errors
    /// When the job is unknown, not this box's, not over, or the disk fails.
    pub async fn put_artifact(
        &self,
        runner: &str,
        id: &str,
        name: &str,
        data: &[u8],
    ) -> Result<(), CiError> {
        Self::runs(&*self.jobs.lock().await, runner, id)?;
        if !Self::artifact_name_ok(name) {
            return Err(CiError::Invalid(
                "an artifact's name is letters, digits, . _ and -",
            ));
        }
        if data.len() > ArtifactLimit::Bytes.get() {
            return Err(CiError::Invalid("an artifact is at most 24 MiB"));
        }
        // One at a time: the room counted here is taken before the next
        // artifact counts it.
        let _admitted = self.admission.lock().await;
        let held = self.artifacts_held().await;
        let room = (ArtifactLimit::TotalMib.get() as u64) << 20;
        if held + data.len() as u64 > room {
            return Err(CiError::Full("the edge holds as many artifacts as it can"));
        }
        let dir = self.artifacts_dir(id);
        tokio::fs::create_dir_all(&dir).await?;
        let mut count = 0;
        let mut files = tokio::fs::read_dir(&dir).await?;
        while let Some(f) = files.next_entry().await? {
            if f.file_name().to_string_lossy().starts_with('.') {
                // An upload that broke off: nobody else is writing here.
                let _ = tokio::fs::remove_file(f.path()).await;
                continue;
            }
            if f.file_name().to_string_lossy() == format!("{name}.tar.gz") {
                return Err(CiError::Invalid(
                    "the job already has an artifact by that name",
                ));
            }
            count += 1;
        }
        if count >= ArtifactLimit::PerJob.get() {
            return Err(CiError::Full("a job hands over at most 16 artifacts"));
        }
        let part = dir.join(format!(".{name}.part"));
        let published = match tokio::fs::write(&part, data).await {
            Ok(()) => {
                // The job may have ended while the disk was busy, and its
                // folder goes with it.
                let jobs = self.jobs.lock().await;
                Self::runs(&jobs, runner, id).and_then(|()| {
                    std::fs::rename(&part, dir.join(format!("{name}.tar.gz"))).map_err(Into::into)
                })
            }
            Err(e) => Err(e.into()),
        };
        if published.is_err() {
            let _ = tokio::fs::remove_file(&part).await;
        }
        published
    }

    /// Checks that `runner` runs job `id` now.
    fn runs(jobs: &HashMap<String, Job>, runner: &str, id: &str) -> Result<(), CiError> {
        let job = jobs.get(id).ok_or(CiError::NotFound)?;
        if job.runner.as_deref() == Some(runner) && job.state == JobState::Running {
            Ok(())
        } else {
            Err(CiError::Forbidden)
        }
    }

    /// Checks that job `id` is `origin`'s and over.
    async fn sent_and_over(&self, origin: &str, id: &str) -> Result<(), CiError> {
        let jobs = self.jobs.lock().await;
        let job = jobs
            .get(id)
            .filter(|j| j.origin == origin)
            .ok_or(CiError::NotFound)?;
        if job.state.finished() {
            Ok(())
        } else {
            Err(CiError::Invalid("the job is not over yet"))
        }
    }

    /// The names of a finished job's artifacts, for the box that sent it.
    ///
    /// # Errors
    /// When the job is unknown, not this box's, not over, or the disk fails.
    pub async fn artifact_names(&self, origin: &str, id: &str) -> Result<Vec<String>, CiError> {
        self.sent_and_over(origin, id).await?;
        let mut names = Vec::new();
        if let Ok(mut files) = tokio::fs::read_dir(self.artifacts_dir(id)).await {
            while let Some(f) = files.next_entry().await? {
                let file = f.file_name().to_string_lossy().into_owned();
                if let Some(name) = file.strip_suffix(".tar.gz") {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    /// One artifact of a finished job, which leaves the edge as it goes.
    ///
    /// # Errors
    /// When the job is unknown, not this box's, not over, or the disk fails.
    pub async fn take_artifact(
        &self,
        origin: &str,
        id: &str,
        name: &str,
    ) -> Result<Vec<u8>, CiError> {
        self.sent_and_over(origin, id).await?;
        if !Self::artifact_name_ok(name) {
            return Err(CiError::NotFound);
        }
        let path = self.artifacts_dir(id).join(format!("{name}.tar.gz"));
        let data = tokio::fs::read(&path)
            .await
            .map_err(|_| CiError::NotFound)?;
        let _ = tokio::fs::remove_file(&path).await;
        Ok(data)
    }
}

#[cfg(test)]
mod tests;
