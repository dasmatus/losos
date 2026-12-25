//! A queue in a directory of its own, for this module's tests.

use std::path::PathBuf;
use std::time::Duration;

use super::{Ci, CiError, Claimed, JobSpec, JobView};

/// The queue and its directory, which goes with it.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(super) struct Bench {
    ci: Ci,
    dir: PathBuf,
}

impl Bench {
    pub(super) async fn open() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "losos-ci-bench-{}-{}",
            std::process::id(),
            crate::identity::random_hex(8).unwrap()
        ));
        Self {
            ci: Ci::open(&dir).await.unwrap(),
            dir,
        }
    }

    /// A ten minute job of `origin`.
    pub(super) async fn submit(&self, origin: &str) -> Result<String, CiError> {
        let spec = JobSpec {
            name: "build".into(),
            payload: serde_json::json!({ "steps": [] }),
            timeout_secs: 600,
            repo: "matus/site".into(),
            commit: "a".repeat(40),
        };
        self.ci.submit(origin, spec, vec![1]).await
    }

    pub(super) async fn claim(&self, runner: &str) -> Option<Claimed> {
        self.ci.claim(runner, true, Duration::ZERO).await.unwrap()
    }

    pub(super) async fn view(&self, origin: &str, id: &str) -> JobView {
        let mut views = self.ci.jobs(origin, &[(id.to_string(), 0)]).await;
        views.remove(0)
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
