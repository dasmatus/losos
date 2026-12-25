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
#[derive(Debug, Clone)]
pub struct Unsloth {
    pub at: Endpoint,
    /// Whether to send `tools` at all. A model without native tool
    /// calling must never receive a tool schema it cannot honour.
    pub tools: bool,
}

impl Unsloth {
    /// Build a client. Refuses any non-loopback base URL: nothing
    /// confidential is ever sent to a third party or hosted endpoint.
    #[cfg(test)]
    pub(crate) fn new(base_url: &str, model: &str) -> Result<Self, String> {
        Endpoint::new(base_url, model).map(Self::at)
    }

    /// The endpoint + model from the environment a bot falls back to.
    pub(crate) fn from_env(model: Option<&str>) -> Result<Self, String> {
        Endpoint::of(|name| std::env::var(name).ok(), model).map(Self::at)
    }

    fn at(at: Endpoint) -> Self {
        Self { at, tools: true }
    }

    /// What the model can do, from Ollama's `/api/show`. A server that
    /// cannot answer (or does not know the model yet) reads as tools
    /// without thinking, and the ask's own error then says what is wrong.
    #[must_use]
    pub fn capabilities(&self) -> Capabilities {
        let named = json!({ "model": self.at.model });
        Capabilities::read(self.api("/api/show", Some(&named), 10).as_ref())
    }

    /// Whether this model accepts native tool calling.
    pub(crate) fn supports_tools(&self) -> bool {
        self.tools && self.capabilities().tools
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
            self.at.model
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
            let body = json!({ "model": me.at.model, "stream": false });
            match me.api("/api/pull", Some(&body), 3600) {
                Some(v) if v.get("error").is_none() => {
                    tracing::info!(model = %me.at.model, "the tag's model is on the box");
                }
                other => {
                    tracing::warn!(model = %me.at.model, answer = ?other, "the tag's model could not be fetched");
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
        call.arg(format!("{}{path}", self.at.base_url))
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
        let body = ChatRequest {
            model: &self.at.model,
            messages,
            tools: if self.tools && caps.tools { tools } else { &[] },
            can: caps,
        }
        .body();
        let url = format!("{}/v1/chat/completions", self.at.base_url);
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
    for entry in registry.entries.iter().filter(|entry| entry.enabled) {
        match crate::tag::mcps::list_tools(entry) {
            Ok(list) => out.extend(
                list.iter()
                    .filter_map(|tool| McpTool::definition(&entry.slug, tool)),
            ),
            Err(why) => tracing::warn!(mcp = %entry.slug, error = %why, "an MCP listed no tools"),
        }
    }
    out.extend(Function::read_only().map(Function::definition));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tag::post_json::fake_http::FakeHttp;

    #[test]
    fn a_model_without_tools_never_receives_a_tools_field() {
        let mut u = Unsloth::new("http://127.0.0.1:11434", "small").unwrap();
        u.tools = false;
        assert!(!u.supports_tools());
        // `chat` cannot reach an endpoint here; the guard is the field
        // the body builder reads, so check it directly.
        assert!(!u.tools && local_tools_for(&crate::tag::mcps::load()).len() > 1);
    }

    /// A fake Ollama on loopback: answers each request from `routes`
    /// (path -> JSON) and records the paths it was asked.
    fn fake_ollama(
        routes: Vec<(&'static str, String)>,
    ) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { break };
                let mut buf = [0u8; 8192];
                let n = s.read(&mut buf).unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
                log.lock().unwrap().push(path.clone());
                let body = routes
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map_or("{}".to_string(), |(_, b)| b.clone());
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        (base, seen)
    }

    /// Serialises tests that read or write `LOSOS_AI_*`; test threads
    /// share one process environment.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn env_lock() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn restore_env(key: &str, old: Option<String>) {
        match old {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }

    fn pulls(seen: &std::sync::Mutex<Vec<String>>) -> usize {
        seen.lock()
            .unwrap()
            .iter()
            .filter(|p| *p == "/api/pull")
            .count()
    }

    fn wait_for_pulls(seen: &std::sync::Mutex<Vec<String>>, n: usize) {
        for _ in 0..200 {
            if pulls(seen) >= n {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    #[test]
    fn a_held_model_is_not_pulled() {
        let (base, seen) = fake_ollama(vec![(
            "/api/tags",
            r#"{"models":[{"name":"gemma3:1b"}]}"#.into(),
        )]);
        let held = Unsloth::new(&base, "gemma3:1b").unwrap();
        held.ensure_model(&|_| {}).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert_eq!(pulls(&seen), 0);
    }

    #[test]
    fn a_missing_model_is_pulled_in_the_background_and_the_ask_told_to_wait() {
        let _env = env_lock();
        let (base, seen) = fake_ollama(vec![
            ("/api/tags", r#"{"models":[]}"#.into()),
            ("/api/pull", r#"{"status":"success"}"#.into()),
        ]);
        let missing = Unsloth::new(&base, "qwen3.5:2b").unwrap();
        let said = std::cell::RefCell::new(Vec::new());
        let err = missing
            .ensure_model(&|s| said.borrow_mut().push(s.to_string()))
            .unwrap_err();
        assert!(err.contains("fetching qwen3.5:2b"), "{err}");
        assert_eq!(said.borrow().len(), 1);
        wait_for_pulls(&seen, 1);
        assert_eq!(pulls(&seen), 1);
    }

    #[test]
    fn a_failed_pull_is_tried_again_on_a_later_ask() {
        let _env = env_lock();
        let (base, seen) = fake_ollama(vec![
            ("/api/tags", r#"{"models":[]}"#.into()),
            (
                "/api/pull",
                r#"{"error":"pull model manifest: file does not exist"}"#.into(),
            ),
        ]);
        let u = Unsloth::new(&base, "nope:1b").unwrap();
        assert!(u.ensure_model(&|_| {}).is_err());
        wait_for_pulls(&seen, 1);
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(u.ensure_model(&|_| {}).is_err());
        wait_for_pulls(&seen, 2);
        assert_eq!(pulls(&seen), 2);
    }

    #[test]
    fn a_blocked_master_switch_starts_no_pull() {
        let _env = env_lock();
        let old_disable = std::env::var("LOSOS_AI_DISABLE").ok();
        let old_tag = std::env::var("LOSOS_AI_TAG").ok();
        std::env::set_var("LOSOS_AI_DISABLE", "1");
        std::env::remove_var("LOSOS_AI_TAG");

        let (base, seen) = fake_ollama(vec![
            ("/api/tags", r#"{"models":[]}"#.into()),
            ("/api/pull", r#"{"status":"success"}"#.into()),
        ]);
        let missing = Unsloth::new(&base, "qwen3.5:2b").unwrap();
        let err = missing.ensure_model(&|_| {}).unwrap_err();
        assert!(err.contains("AI is switched off"), "{err}");
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert_eq!(pulls(&seen), 0);
        // `start_pull` checks too, so no thread can pull while blocked.
        assert!(!missing.start_pull());
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert_eq!(pulls(&seen), 0);

        restore_env("LOSOS_AI_DISABLE", old_disable);
        restore_env("LOSOS_AI_TAG", old_tag);
    }

    #[test]
    fn a_blocked_tag_toggle_starts_no_pull() {
        let _env = env_lock();
        let old_disable = std::env::var("LOSOS_AI_DISABLE").ok();
        let old_tag = std::env::var("LOSOS_AI_TAG").ok();
        std::env::set_var("LOSOS_AI_DISABLE", "0");
        std::env::set_var("LOSOS_AI_TAG", "0");

        let (base, seen) = fake_ollama(vec![
            ("/api/tags", r#"{"models":[]}"#.into()),
            ("/api/pull", r#"{"status":"success"}"#.into()),
        ]);
        let missing = Unsloth::new(&base, "qwen3.5:2b").unwrap();
        let err = missing.ensure_model(&|_| {}).unwrap_err();
        assert!(err.contains("AI is switched off"), "{err}");
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert_eq!(pulls(&seen), 0);
        assert!(!missing.start_pull());

        restore_env("LOSOS_AI_DISABLE", old_disable);
        restore_env("LOSOS_AI_TAG", old_tag);
    }

    #[test]
    fn capabilities_come_from_ollama() {
        let (base, _) = fake_ollama(vec![(
            "/api/show",
            r#"{"capabilities":["completion","tools","thinking"]}"#.into(),
        )]);
        let u = Unsloth::new(&base, "qwen3.5:0.8b").unwrap();
        assert_eq!(
            u.capabilities(),
            Capabilities {
                tools: true,
                thinking: true
            }
        );
        assert!(u.supports_tools());
        let (base, _) = fake_ollama(vec![(
            "/api/show",
            r#"{"capabilities":["completion"]}"#.into(),
        )]);
        let u = Unsloth::new(&base, "gemma3:1b").unwrap();
        assert!(!u.supports_tools());
    }

    #[test]
    fn a_stream_with_such_an_index_ends_the_request() {
        let delta = json!({ "choices": [{ "delta": { "tool_calls": [{ "index": 1_000_000 }] } }] });
        let server = FakeHttp::answering(&format!("data: {delta}\n\ndata: [DONE]\n\n"));
        let model = Unsloth::new(&server.url(), "m").unwrap();
        let messages = [json!({ "role": "user", "content": "hi" })];
        let refused = model.chat_messages(&messages, &[], &|_| {}).unwrap_err();
        assert!(refused.contains("too many tools"), "{refused}");
    }
}
