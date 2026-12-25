//! The model servers as systemd units.

use super::{unix_http, HeadFuture, HeadSpec, Heads, InferenceOpts, SystemdHeads};
use std::path::PathBuf;
use std::time::Duration;

impl SystemdHeads {
    #[must_use]
    pub fn new(opts: &InferenceOpts) -> Self {
        Self {
            env_dir: PathBuf::from(&opts.env_dir),
            socket_dir: PathBuf::from(&opts.socket_dir),
        }
    }

    pub(super) async fn systemctl(verb: &str, group: &str) -> Result<(), String> {
        let unit = format!("losos-llm-head@{group}.service");
        let out = tokio::process::Command::new("systemctl")
            .args([verb, "--no-block", &unit])
            .output()
            .await
            .map_err(|e| format!("systemctl: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "systemctl {verb} {unit}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }
}

impl Heads for SystemdHeads {
    fn start<'a>(&'a self, group: &'a str, spec: &'a HeadSpec) -> HeadFuture<'a, ()> {
        Box::pin(async move {
            let path = self.env_dir.join(format!("{group}.env"));
            let tmp = self.env_dir.join(format!(".{group}.env.tmp"));
            tokio::fs::write(&tmp, spec.env())
                .await
                .map_err(|e| format!("{}: {e}", tmp.display()))?;
            tokio::fs::rename(&tmp, &path)
                .await
                .map_err(|e| format!("{}: {e}", path.display()))?;
            // A restart, so a head that is still up picks up the new members.
            Self::systemctl("restart", group).await
        })
    }

    fn stop<'a>(&'a self, group: &'a str) -> HeadFuture<'a, ()> {
        Box::pin(async move {
            Self::systemctl("stop", group).await?;
            let _ = tokio::fs::remove_file(self.env_dir.join(format!("{group}.env"))).await;
            Ok(())
        })
    }

    fn request<'a>(
        &'a self,
        group: &'a str,
        method: &'a str,
        path: &'a str,
        body: Option<Vec<u8>>,
        timeout: Duration,
    ) -> HeadFuture<'a, (u16, Vec<u8>)> {
        Box::pin(async move {
            let socket = self.socket_dir.join(format!("{group}.sock"));
            tokio::time::timeout(timeout, Box::pin(unix_http(&socket, method, path, body)))
                .await
                .map_err(|_| "the model took too long to answer".to_string())?
        })
    }
}
