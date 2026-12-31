//! One run of OpenCode in its own container, the unit `losos-repair`
//! (`modules/repair.nix`). It gets the prompt and the model as files, and
//! what it prints comes back as one.

use std::io::Read;
use std::path::PathBuf;
use std::process::Command;

use losos_repair_core::{Fault, Model};

/// The folder the unit reads and writes, on `/run`, root's alone.
pub(super) struct OpenCode {
    dir: PathBuf,
}

/// How much of its output is read.
enum Most {
    Bytes = 1 << 20,
}

impl OpenCode {
    pub(super) fn from_env() -> Self {
        let dir = std::env::var_os("LOSOS_REPAIR_RUN");
        Self {
            dir: dir.map_or_else(|| PathBuf::from("/run/losos-repair"), PathBuf::from),
        }
    }

    /// What it printed, empty when the model did not answer in time.
    pub(super) fn ask(&self, model: Model, prompt: &str) -> Result<String, Fault> {
        let answer = self.run(model, prompt).map_err(|error| {
            tracing::error!(?error, "OpenCode did not run");
            Fault
        });
        for file in ["prompt", "model", "answer"] {
            let _ = std::fs::remove_file(self.dir.join(file));
        }
        answer
    }

    fn run(&self, model: Model, prompt: &str) -> anyhow::Result<String> {
        let write = crate::io_backend::atomic_write_secret;
        write(&self.dir.join("prompt"), prompt.as_bytes())?;
        write(
            &self.dir.join("model"),
            format!("MODEL=opencode/{}\n", model.id()).as_bytes(),
        )?;
        // It ends by itself when OpenCode does, or when its time is up. No
        // answer and a limit are both a success to systemd.
        let status = Command::new("systemctl")
            .args(["start", "losos-repair.service"])
            .status()?;
        let result = Self::result()?;
        tracing::info!(model = model.id(), result, "OpenCode ended");
        anyhow::ensure!(
            status.success() || matches!(result.as_str(), "timeout" | "oom-kill"),
            "its container ended with {result}"
        );
        let mut answer = Vec::new();
        std::fs::File::open(self.dir.join("answer"))?
            .take(Most::Bytes as u64)
            .read_to_end(&mut answer)?;
        Ok(String::from_utf8_lossy(&answer).into_owned())
    }

    /// How systemd says the last run ended.
    fn result() -> anyhow::Result<String> {
        let show = [
            "show",
            "--property=Result",
            "--value",
            "losos-repair.service",
        ];
        let said = Command::new("systemctl").args(show).output()?;
        Ok(String::from_utf8_lossy(&said.stdout).trim().to_owned())
    }
}
