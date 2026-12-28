//! LosOS Tag's model: the box's own **Ollama**, reached with **thin raw
//! HTTP**: no custom harness, no hosted endpoint, no API key, nothing
//! leaves the box.
//!
//! Ollama serves an OpenAI-compatible API. We speak the one stable
//! surface: `POST {base}/v1/chat/completions`, with Server-Sent-Events
//! streaming (`stream: true`), **native tool calling** (`tools`,
//! `tool_choice`, `tool_calls` back) and **thinking traces**
//! (`reasoning_content` / `reasoning` deltas, `reasoning_effort`). Which of
//! the two a model has is read from Ollama's `/api/show` capabilities, so
//! a model without tools never receives a `tools` field and one without
//! thinking never receives a reasoning one. A model the box has not pulled
//! yet starts a background `/api/pull` on its first ask; that ask is told
//! to come back ([`Unsloth::ensure_model`]). No model is pulled while
//! [`crate::ai::blocked`] returns true for `"TAG"`.
//!
//! The endpoint is **loopback only** and keyless, so queries and material
//! stay on the box. See `modules/tag.nix` and `modules/builder.nix`.
//!
//! The type keeps its old name, `Unsloth`, from when the endpoint was an
//! Unsloth server nothing on the box ran.
//!
//! Which model an ask gets, what is sent and how the stream is read are
//! `losos_ai_core::tag::model`'s: this is curl, its child process and the
//! background pull.
//!
//! # Tools
//!
//! [`local_tools_for`] is `losos_search` plus one `OpenAI` function per tool
//! advertised by an enabled, registered MCP server
//! ([`crate::tag::mcps`]). A model without tools never receives a `tools`
//! field at all. Skills are deliberately *not* tools: they are prose
//! instructions an ask names.

use std::io::{BufRead, BufReader};
use std::sync::{Mutex, PoisonError};

use serde_json::{json, Value};

pub use losos_ai_core::tag::model::{Capabilities, Reply, ToolCall};
use losos_ai_core::tag::model::{ChatRequest, Endpoint, Function, McpTool, ModelStream, Progress};

use super::post_json::PostJson;

/// The box's Ollama as an OpenAI-compatible endpoint. Loopback only; no key.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(at))]
pub struct Unsloth {
    at: Endpoint,
    /// Whether to send `tools` at all. A model without native tool
    /// calling must never receive a tool schema it cannot honour.
    tools: bool,
}

impl Unsloth {
    /// The endpoint + model from the environment a bot falls back to.
    pub(crate) fn from_env(model: Option<&str>) -> Result<Self, String> {
        Endpoint::of(|name| std::env::var(name).ok(), model).map(Self::with)
    }

    fn with(at: Endpoint) -> Self {
        Self { at, tools: true }
    }

    /// What the model can do, from Ollama's `/api/show`. A server that
    /// cannot answer (or does not know the model yet) reads as tools
    /// without thinking, and the ask's own error then says what is wrong.
    #[must_use]
    pub fn capabilities(&self) -> Capabilities {
        let named = json!({ "model": self.at.model() });
        Capabilities::read(self.api("/api/show", Some(&named), 10).as_ref())
    }

    /// Whether this model accepts native tool calling.
    pub(crate) fn supports_tools(&self) -> bool {
        self.tools && self.capabilities().tools()
    }

    /// Whether Ollama already holds the model.
    pub(crate) fn has_model(&self) -> Option<bool> {
        self.at.is_held(&self.api("/api/tags", None, 10)?)
    }

    /// Make sure the box holds the model. A model it does not hold yet is
    /// pulled in the background (once, however many asks name it), and
    /// this ask is told to come back: the queue answers one ask at a time,
    /// so it must not wait out a download of gigabytes. With a mesh
    /// configured, the caller's fallback answers this ask meanwhile.
    pub(crate) fn ensure_model(&self, say: &dyn Fn(&str)) -> Result<(), String> {
        if self.has_model() != Some(false) {
            return Ok(());
        }
        if crate::ai::blocked("TAG") {
            return Err(
                "AI is switched off on this box (losos.ai.disable); LosOS Tag's model is not fetched"
                    .into(),
            );
        }
        if self.start_pull() {
            say("is fetching its model");
        }
        Err(format!(
            "the box is fetching {}; ask again in a few minutes",
            self.at.model()
        ))
    }

    /// Start a background pull unless one for this model is running.
    /// Whether this call started it.
    fn start_pull(&self) -> bool {
        static PULLING: Mutex<Vec<String>> = Mutex::new(Vec::new());
        if crate::ai::blocked("TAG") {
            return false;
        }
        let key = self.at.pull_key();
        {
            let mut pulling = PULLING.lock().unwrap_or_else(PoisonError::into_inner);
            if pulling.contains(&key) {
                return false;
            }
            pulling.push(key.clone());
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let body = json!({ "model": me.at.model(), "stream": false });
            match me.api("/api/pull", Some(&body), 3600) {
                Some(v) if v.get("error").is_none() => {
                    tracing::info!(model = %me.at.model(), "the tag's model is on the box");
                }
                other => {
                    tracing::warn!(model = %me.at.model(), answer = ?other, "the tag's model could not be fetched");
                }
            }
            PULLING
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .retain(|k| *k != key);
        });
        true
    }

    /// One JSON call to Ollama's own API on loopback; `None` on any failure.
    fn api(&self, path: &str, body: Option<&Value>, max_secs: u32) -> Option<Value> {
        let mut call = std::process::Command::new("curl");
        call.arg("-fsS").arg("--max-time").arg(max_secs.to_string());
        if let Some(body) = body {
            call.arg("-X")
                .arg("POST")
                .arg("-H")
                .arg("Content-Type: application/json")
                .arg("-d")
                .arg(serde_json::to_string(body).ok()?);
        }
        call.arg(format!("{}{path}", self.at.base_url()))
            .stderr(std::process::Stdio::null())
            .stdin(std::process::Stdio::null());
        let out = call.output().ok()?;
        if !out.status.success() || out.stdout.len() > 1024 * 1024 {
            return None;
        }
        serde_json::from_slice(&out.stdout).ok()
    }

    /// One round with the whole message list, so a caller can append the
    /// assistant's `tool_calls` and the `role: "tool"` answers and ask
    /// again. A model without tools never sees a `tools` field.
    pub(crate) fn chat_messages(
        &self,
        messages: &[Value],
        tools: &[Value],
        say: &dyn Fn(&str),
    ) -> Result<Reply, String> {
        let caps = self.capabilities();
        let body = ChatRequest::build()
            .model(self.at.model())
            .messages(messages)
            .tools(if self.tools && caps.tools() {
                tools
            } else {
                &[]
            })
            .can(caps)
            .done()
            .body();
        let url = format!("{}/v1/chat/completions", self.at.base_url());
        let mut call = PostJson::new(&url, &body, 1700);
        call.curl().args(["-N", "-H", "Accept: text/event-stream"]);
        let mut child = call
            .start()
            .map_err(|e| format!("the box's model did not answer: {e}"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "no stream from the box's model".to_string())?;
        let mut stream = ModelStream::default();
        for line in BufReader::new(stdout).lines() {
            let line = line.map_err(|e| format!("reading the model's stream: {e}"))?;
            match stream.take(&line, say) {
                Ok(Progress::More) => {}
                Ok(Progress::Ended) => break,
                Err(why) => {
                    PostJson::stop(&mut child);
                    return Err(why);
                }
            }
        }
        PostJson::finished(child).map_err(|e| format!("the box's model answered {e}"))?;
        Ok(stream.reply())
    }
}

/// The native tools the model may ask for, against one registry, so a turn
/// can use the same allowlist it will dispatch from: the box's own graded
/// search, one function per tool of each enabled registered MCP, and the
/// read-only views. One MCP's bad `tools/list` costs only that MCP its
/// tools; it never fails the turn.
pub fn local_tools_for(registry: &crate::tag::mcps::Registry) -> Vec<Value> {
    let mut out = vec![Function::Search.definition()];
    for entry in registry.entries().iter().filter(|entry| entry.enabled()) {
        match crate::tag::mcps::list_tools(entry) {
            Ok(list) => out.extend(
                list.iter()
                    .filter_map(|tool| McpTool::definition(entry.slug(), tool)),
            ),
            Err(why) => tracing::warn!(mcp = %entry.slug(), error = %why, "an MCP listed no tools"),
        }
    }
    out.extend(Function::read_only().map(Function::definition));
    out
}

#[cfg(test)]
mod at_address;
#[cfg(test)]
mod tests;
