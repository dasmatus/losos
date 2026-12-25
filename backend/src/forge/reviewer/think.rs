//! A short answer in words from the box's model: an issue broken into
//! steps, or its discussion summed up. The model reasons first and is asked
//! again without reasoning when that runs away; the answer stops at the first
//! sentence it repeats (`losos_ai_guard`). Yes-or-no review questions stay
//! with [`super::model::Ollama::reply`], which reads the first token's odds.

use super::model::Ollama;
use losos_ai_guard::{Chunk, Mode, Step, Turn};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

/// Seconds one request may take: the reasoning and the answer together.
#[derive(Debug, Clone, Copy)]
enum Wait {
    Request = 600,
}

impl Ollama {
    /// The answer to `user`, at most `max_tokens` long.
    ///
    /// # Errors
    /// When curl or Ollama fails, or the model gives no answer.
    pub fn answer(&self, system: &str, user: &str, max_tokens: u32) -> anyhow::Result<String> {
        for &mode in Mode::order(self.config().thinking()) {
            let mut turn = Turn::new(mode);
            if self.stream(&mut turn, system, user, max_tokens)? == Step::Again {
                continue;
            }
            if turn.answer().is_empty() {
                break;
            }
            return Ok(turn.answer().to_string());
        }
        anyhow::bail!("the model gave no answer")
    }

    /// One streamed request in `turn`'s mode, read until done or cut.
    fn stream(
        &self,
        turn: &mut Turn,
        system: &str,
        user: &str,
        max_tokens: u32,
    ) -> anyhow::Result<Step> {
        let body = turn
            .mode()
            .chat(
                self.config().model(),
                self.config().context(),
                max_tokens,
                system,
                user,
            )
            .to_string();
        let mut child = self.curl()?;
        child
            .stdin
            .take()
            .ok_or_else(|| anyhow::anyhow!("curl has no stdin"))?
            .write_all(body.as_bytes())?;
        let out = child
            .stdout
            .take()
            .ok_or_else(|| anyhow::anyhow!("curl has no stdout"))?;
        let mut step = Step::More;
        for line in BufReader::new(out).lines() {
            let Some(chunk) = Chunk::parse(&line?) else {
                continue;
            };
            if let Some(why) = chunk.error() {
                let _ = child.kill();
                let _ = child.wait();
                anyhow::bail!("ollama: {why}");
            }
            step = turn.take(&chunk);
            if step != Step::More {
                break;
            }
        }
        // A cut answer leaves the model writing: closing the request stops it.
        let _ = child.kill();
        let status = child.wait()?;
        if step == Step::More {
            anyhow::bail!("the answer ended before the model said it was done ({status})");
        }
        Ok(step)
    }

    fn curl(&self) -> anyhow::Result<Child> {
        Ok(Command::new(self.config().curl())
            .args([
                "--silent",
                "--show-error",
                "--fail-with-body",
                "--no-buffer",
            ])
            .args(["--max-time", &(Wait::Request as u32).to_string()])
            .args(["--header", "Content-Type: application/json"])
            .args(["--data-binary", "@-"])
            .arg(format!("{}/api/chat", self.config().url()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?)
    }
}

#[cfg(test)]
mod tests;
