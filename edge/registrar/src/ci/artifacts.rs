//! A job's build outputs on their way home. The box that ran a mesh job
//! hands its `actions/upload-artifact` files here as it goes (`put`); the
//! box that sent the job lists and takes them once the job is over
//! (`names`, `take`), and each goes from the edge as it is taken. They live in `artifacts/<job>/` beside the archives
//! and are forgotten with the job.

use std::path::PathBuf;

use super::{Ci, CiError, JobState};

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
                total += f.metadata().await.map(|m| m.len()).unwrap_or(0);
            }
        }
        total
    }

    /// Keep `data` as `name` for job `id`, which `runner` runs now.
    pub async fn put_artifact(
        &self,
        runner: &str,
        id: &str,
        name: &str,
        data: &[u8],
    ) -> Result<(), CiError> {
        {
            let jobs = self.jobs.lock().await;
            let job = jobs.get(id).ok_or(CiError::NotFound)?;
            if job.runner.as_deref() != Some(runner) || job.state != JobState::Running {
                return Err(CiError::Forbidden);
            }
        }
        if !Self::artifact_name_ok(name) {
            return Err(CiError::Invalid(
                "an artifact's name is letters, digits, . _ and -",
            ));
        }
        if data.len() > ArtifactLimit::Bytes.get() {
            return Err(CiError::Invalid("an artifact is at most 24 MiB"));
        }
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
        tokio::fs::write(&part, data).await?;
        tokio::fs::rename(&part, dir.join(format!("{name}.tar.gz"))).await?;
        Ok(())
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
mod tests {
    use super::super::{Ci, CiError, JobSpec, JobState, Report};
    use std::time::Duration;

    #[tokio::test]
    async fn the_runner_puts_and_the_sender_takes_once() {
        let dir = std::env::temp_dir().join(format!("losos-ci-art-{}", std::process::id()));
        let ci = Ci::open(&dir).await.unwrap();
        let spec = JobSpec {
            name: "Build / nix".into(),
            payload: serde_json::json!({ "steps": [] }),
            timeout_secs: 600,
            repo: "matus/site".into(),
            commit: "a".repeat(40),
        };
        let id = ci.submit("boxa", spec, b"tar".to_vec()).await.unwrap();
        assert!(ci.put_artifact("boxb", &id, "site", b"x").await.is_err());
        let got = ci
            .claim("boxb", true, Duration::from_secs(1))
            .await
            .unwrap();
        assert_eq!(got.map(|c| c.id), Some(id.clone()));
        assert!(matches!(
            ci.put_artifact("boxc", &id, "site", b"x").await,
            Err(CiError::Forbidden)
        ));
        assert!(ci.put_artifact("boxb", &id, "../x", b"x").await.is_err());
        ci.put_artifact("boxb", &id, "site", b"bytes")
            .await
            .unwrap();
        assert!(ci
            .put_artifact("boxb", &id, "site", b"again")
            .await
            .is_err());
        assert!(
            ci.artifact_names("boxa", &id).await.is_err(),
            "not over yet"
        );
        let end = Report {
            state: Some(JobState::Success),
            ..Report::default()
        };
        ci.update("boxb", &id, end).await.unwrap();
        assert!(
            ci.artifact_names("boxb", &id).await.is_err(),
            "only the sender"
        );
        assert_eq!(ci.artifact_names("boxa", &id).await.unwrap(), ["site"]);
        assert_eq!(
            ci.take_artifact("boxa", &id, "site").await.unwrap(),
            b"bytes"
        );
        assert!(
            ci.take_artifact("boxa", &id, "site").await.is_err(),
            "taken once"
        );
        assert!(ci.artifact_names("boxa", &id).await.unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
