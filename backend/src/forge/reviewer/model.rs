//! The box's one model on its Ollama (`modules/builder.nix`), asked one
//! question at a time over loopback with the context size every feature
//! shares: Ollama reloads the model whenever `num_ctx` changes. Ollama
//! answers one request at a time and queues four; the reviewer never has
//! more than one waiting.

use losos_forge_core::reviewer::model::{Config, Reply, ReplyError, Unset};
use losos_forge_core::reviewer::review::Ask;
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

/// The box's Ollama, asked through curl.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit, new)]
pub struct Ollama {
    config: Config,
}

/// How long one question may take, in seconds. A long piece on two cores
/// is read at about 45 tokens a second and answered at about 7.
#[derive(Debug, Clone, Copy)]
enum Wait {
    Question = 600,
}

impl Ask for Ollama {
    type Error = anyhow::Error;

    fn ask(&self, system: &str, user: &str, max_tokens: u32) -> anyhow::Result<String> {
        self.reply(system, user, max_tokens, false)
            .map(Reply::into_text)
    }
}

impl Ollama {
    /// The model `modules/repos.nix` names from `losos.builder.*` when Build
    /// with AI is on. No URL, no reviewer.
    #[must_use]
    pub fn from_env() -> Option<Ollama> {
        if crate::ai::blocked("REVIEW") && crate::ai::blocked("ISSUES") {
            return None;
        }
        match Config::read(|name| std::env::var(name).ok()) {
            Ok(config) => Some(Ollama { config }),
            Err(Unset::NotLoopback(url)) => {
                tracing::warn!(%url, "LOSOS_REVIEWER_URL is not on loopback; the reviewer is off");
                None
            }
            Err(Unset::Missing) => None,
        }
    }

    /// Ask once and wait for the whole answer.
    /// # Errors
    /// When the work it names fails; the error says why.
    pub fn reply(
        &self,
        system: &str,
        user: &str,
        max_tokens: u32,
        first_tokens: bool,
    ) -> anyhow::Result<Reply> {
        let config = &self.config;
        let body = config
            .chat_body(system, user, max_tokens, first_tokens)
            .to_string();
        let mut child = Command::new(config.curl())
            .args(["--silent", "--show-error", "--fail-with-body"])
            .args(["--max-time", &(Wait::Question as u32).to_string()])
            .args(["--header", "Content-Type: application/json"])
            .args(["--data-binary", "@-"])
            .arg(format!("{}/api/chat", config.url()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .ok_or_else(|| anyhow::anyhow!("curl has no stdin"))?
            .write_all(body.as_bytes())?;
        let out = child.wait_with_output()?;
        let doc: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(ReplyError::refused(&doc, &stderr).into());
        }
        Ok(Reply::read(&doc)?)
    }

    /// Whether Ollama has the model yet: `GET /api/tags`. The builder's loader
    /// pulls it once, the first time the box is online.
    pub(crate) fn has_model(&self) -> anyhow::Result<bool> {
        let out = Command::new(self.config.curl())
            .args(["--silent", "--show-error", "--fail", "--max-time", "10"])
            .arg(format!("{}/api/tags", self.config.url()))
            .stdin(Stdio::null())
            .output()?;
        if !out.status.success() {
            anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
        }
        let tags: Value = serde_json::from_slice(&out.stdout)?;
        Ok(self.config.is_in(&tags))
    }
}
