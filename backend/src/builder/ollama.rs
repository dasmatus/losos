//! Ollama over `curl`, like every other request lososd makes.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

use serde_json::Value;

use super::{Config, Reading, Repair, Request, Slot, Streamed};

/// The model's server, as the configuration names it.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Ollama<'a>(&'a Config);

impl Ollama<'_> {
    /// The models Ollama has: `GET /api/tags`.
    pub(super) fn models(&self) -> anyhow::Result<Vec<String>> {
        let out = Command::new("curl")
            .args(["--silent", "--show-error", "--fail"])
            .args(["--max-time", "3"])
            .arg(format!("{}/api/tags", self.0.url()))
            .stdin(Stdio::null())
            .output()?;
        if !out.status.success() {
            anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
        }
        let doc: Value = serde_json::from_slice(&out.stdout)?;
        Ok(Config::listed(&doc))
    }

    /// Ask the model and read its answer as it comes, calling `progress`
    /// with the lines so far. An answer that starts repeating itself is cut
    /// off there.
    pub(super) fn answer(
        &self,
        req: &Request,
        repair: Option<&Repair>,
        slot: &Slot,
        progress: &dyn Fn(u32),
    ) -> anyhow::Result<Streamed> {
        let body = self.0.chat_body(req, repair).to_string();
        let mut child = Command::new("curl")
            .args(["--silent", "--show-error", "--no-buffer"])
            // Half an hour: at five tokens a second a full answer takes
            // under fifteen minutes.
            .args(["--max-time", "1800"])
            .args(["--header", "Content-Type: application/json"])
            .args(["--data-binary", "@-"])
            .arg(format!("{}/api/chat", self.0.url()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        // Ollama reads the whole body before it answers, so this cannot block
        // on a full pipe in the other direction.
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(body.as_bytes())?;
        }
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| anyhow::anyhow!("curl has no stdout"))?;
        *slot.lock() = Some(child);

        let mut reading = Reading::default();
        for line in BufReader::new(stdout).lines() {
            let heard = reading.take(&line?);
            if heard.wrote() {
                progress(reading.lines());
            }
            if heard.cut() {
                slot.kill();
                break;
            }
            if let Some(tokens) = heard.finished() {
                tracing::info!(
                    prompt_tokens = tokens.prompt(),
                    answer_tokens = tokens.answer(),
                    "a build finished"
                );
            }
        }
        Self::reap(slot, reading.settled())?;
        reading.finish().map_err(anyhow::Error::msg)
    }

    /// Wait for the `curl` to exit. Its failure counts only when the answer
    /// was not `settled` by then.
    fn reap(slot: &Slot, settled: bool) -> anyhow::Result<()> {
        let child = slot.lock().take();
        let Some(mut child) = child else {
            return Ok(());
        };
        let status = child.wait()?;
        if !status.success() && !settled {
            let mut stderr = String::new();
            if let Some(mut pipe) = child.stderr.take() {
                let _ = pipe.read_to_string(&mut stderr);
            }
            anyhow::bail!("curl: {status}: {}", stderr.trim());
        }
        Ok(())
    }
}
