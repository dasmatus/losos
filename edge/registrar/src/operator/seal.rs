//! Sealing a secret on the edge.

use super::{not_served, NotServed, Operator, Sealed, SEAL_TIMEOUT, SELF_UNIT};
use miette::Result;
use std::process::Stdio;
use tokio::io::AsyncWriteExt;

impl Operator {
    pub(super) async fn run_seal(
        &self,
        args: &[&str],
        stdin: Option<&str>,
    ) -> Result<Sealed, NotServed> {
        let Some(seal) = &self.seal else {
            return Err(not_served(
                503,
                "this edge has no seal script (--seal-credential)",
            ));
        };
        let mut cmd = if let Some(run) = &seal.systemd_run {
            let mut c = tokio::process::Command::new(run);
            c.args([
                "--pipe",
                "--wait",
                "--collect",
                "--quiet",
                "--service-type=exec",
                &format!("--setenv=LOSOS_SEAL_DEFER={SELF_UNIT}"),
                "--",
            ])
            .arg(&seal.script);
            c
        } else {
            let mut c = tokio::process::Command::new(&seal.script);
            c.env("LOSOS_SEAL_DEFER", SELF_UNIT);
            c
        };
        cmd.args(args)
            .stdin(if stdin.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        let mut child = cmd
            .spawn()
            .map_err(|e| not_served(500, format!("start the seal script: {e}")))?;
        if let (Some(value), Some(mut pipe)) = (stdin, child.stdin.take()) {
            // The value travels on this pipe only: never an argument, an
            // environment variable or a file.
            pipe.write_all(value.as_bytes())
                .await
                .map_err(|e| not_served(500, format!("hand the value over: {e}")))?;
            drop(pipe);
        }
        let out = tokio::time::timeout(SEAL_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| not_served(504, "the seal script did not finish"))?
            .map_err(|e| not_served(500, format!("the seal script: {e}")))?;
        let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
        Ok(if out.status.success() {
            Sealed {
                ok: true,
                output: text(&out.stdout),
            }
        } else {
            Sealed {
                ok: false,
                output: text(&out.stderr),
            }
        })
    }

    /// Seal `value` as `name`.
    pub(crate) async fn set_secret(&self, name: &str, value: &str) -> Result<Sealed, NotServed> {
        self.run_seal(&[name], Some(value)).await
    }
}
