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
//! yet is pulled with `/api/pull` before its first ask ([`Unsloth::ensure_model`]).
//! The endpoint is **loopback only** and keyless, so queries and material
//! stay on the box. See `modules/tag.nix` and `modules/builder.nix`.
//!
//! The type keeps its old name, `Unsloth`, from when the endpoint was an
//! Unsloth server nothing on the box ran.
//!
//! Model choice is **per bot**: a [`crate::tag::Assistant`]'s `model`,
//! falling back to the box's `losos.tag.model`, falling back to
//! [`DEFAULT_MODEL`], which matches `losos.tag.model` (Qwen 3.5 0.8B).
//! An assistant saved with an Unsloth repository name before the move is
//! read as the matching Ollama tag ([`ollama_model`]).
//!
//! # Tools
//!
//! [`local_tools`] is `losos_search` plus one OpenAI function per tool
//! advertised by an enabled, registered MCP server
//! ([`crate::tag::mcps`]). Their names are namespaced `mcp__<slug>__<tool>`
//! so two servers cannot collide. A model whose `/v1/models` entry says
//! `tools: false` never receives a `tools` field at all. Results come
//! back to the caller as native `tool_calls`; nothing here executes them.
//! Skills are deliberately *not* tools: they are prose instructions an
//! ask names, and a model that reads them as text cannot be tricked into
//! treating a skill's words as an executable verb.

use std::io::{BufRead, BufReader};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The built-in `@LosOS` assistant's default model, and the box-wide
/// fallback when `LOSOS_TAG_MODEL` is unset. Must stay in lock-step with
/// `losos.tag.model` in `modules/options.nix`: Qwen 3.5 0.8B, a small
/// model with vision, tools and thinking; the model Build with AI uses too.
pub const DEFAULT_MODEL: &str = "qwen3.5:0.8b";

/// The box's Ollama; loopback only.
pub const DEFAULT_BASE_URL: &str = "http://127.0.0.1:11434";

/// `LOSOS_TAG_URL`; the older `LOSOS_TAG_UNSLOTH_URL` and
/// `LOSOS_UNSLOTH_URL` are read too.
pub const URL_ENV: &str = "LOSOS_TAG_URL";
/// `LOSOS_TAG_MODEL`: the box-wide model a bot falls back to.
pub const MODEL_ENV: &str = "LOSOS_TAG_MODEL";

/// One native tool call the model emitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    /// Raw JSON arguments string, as the model wrote it.
    pub arguments: String,
}

/// What one streamed turn produced: the final answer, the **thinking
/// trace** (empty when the model emits none), and any native tool calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub answer: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub thinking: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
}

/// The box's Ollama as an OpenAI-compatible endpoint. Loopback only; no key.
#[derive(Debug, Clone)]
pub struct Unsloth {
    pub base_url: String,
    pub model: String,
    /// Whether to send `tools` at all. A model without native tool
    /// calling must never receive a tool schema it cannot honour.
    pub tools: bool,
}

/// Prefix of every tool that came from a registered MCP server.
pub const MCP_PREFIX: &str = "mcp__";
/// The longest a converted tool's name may be.
pub const MAX_TOOL_NAME_CHARS: usize = 160;

/// Whether `url` is a loopback address: the model never leaves the box.
pub fn is_loopback(url: &str) -> bool {
    let u = url.trim();
    let authority = u
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("")
        .split('@')
        .next_back()
        .unwrap_or("");
    // split host from port, honouring [v6] literals
    let host = if let Some(rest) = authority.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    host == "localhost"
        || host == "::1"
        || host == "0.0.0.0"
        || host
            .parse::<std::net::Ipv4Addr>()
            .map(|ip| ip.is_loopback())
            .unwrap_or(false)
}

impl Unsloth {
    /// Build a client. Refuses any non-loopback base URL: nothing
    /// confidential is ever sent to a third party or hosted endpoint.
    pub fn new(base_url: &str, model: &str) -> Result<Self, String> {
        let base_url = base_url.trim().trim_end_matches('/').to_string();
        if base_url.is_empty() {
            return Err("no model endpoint configured".into());
        }
        if !is_loopback(&base_url) {
            return Err(format!(
                "the model endpoint must be on loopback; refusing {base_url}"
            ));
        }
        let model = if model.trim().is_empty() {
            DEFAULT_MODEL.to_string()
        } else {
            ollama_model(model)
        };
        Ok(Self {
            base_url,
            model,
            tools: true,
        })
    }

    /// The endpoint + model from the environment a bot falls back to.
    pub fn from_env(model: Option<&str>) -> Result<Self, String> {
        let url = std::env::var(URL_ENV)
            .or_else(|_| std::env::var("LOSOS_TAG_UNSLOTH_URL"))
            .or_else(|_| std::env::var("LOSOS_UNSLOTH_URL"))
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
        let model = model
            .filter(|m| !m.trim().is_empty())
            .map(str::to_string)
            .or_else(|| {
                std::env::var(MODEL_ENV)
                    .ok()
                    .filter(|v| !v.trim().is_empty())
            })
            .unwrap_or_else(|| DEFAULT_MODEL.to_string());
        Self::new(&url, &model)
    }

    /// What the model can do, from Ollama's `/api/show`. A server that
    /// cannot answer (or does not know the model yet) reads as tools
    /// without thinking, and the ask's own error then says what is wrong.
    pub fn capabilities(&self) -> Capabilities {
        let unknown = Capabilities {
            tools: true,
            thinking: false,
        };
        let Some(value) = self.api("/api/show", Some(&json!({ "model": self.model })), 10) else {
            return unknown;
        };
        match value.get("capabilities").and_then(Value::as_array) {
            Some(list) => Capabilities::from_list(list),
            None => unknown,
        }
    }

    /// Whether this model accepts native tool calling.
    pub fn supports_tools(&self) -> bool {
        self.tools && self.capabilities().tools
    }

    /// Whether Ollama already holds the model.
    pub fn has_model(&self) -> Option<bool> {
        let value = self.api("/api/tags", None, 10)?;
        let models = value.get("models")?.as_array()?;
        Some(models.iter().any(|m| {
            ["name", "model"]
                .iter()
                .filter_map(|k| m.get(*k).and_then(Value::as_str))
                .any(|n| same_model(n, &self.model))
        }))
    }

    /// Pull the model when the box does not hold it yet, so an assistant
    /// that names a model of its own works on its first ask. Pulls block
    /// (`stream: false`) for as long as the download takes, up to an hour.
    pub fn ensure_model(&self, say: &dyn Fn(&str)) -> Result<(), String> {
        if self.has_model() != Some(false) {
            return Ok(());
        }
        say("is fetching its model");
        let body = json!({ "model": self.model, "stream": false });
        match self.api("/api/pull", Some(&body), 3600) {
            Some(v) if v.get("error").is_none() => Ok(()),
            Some(v) => Err(format!(
                "the box could not fetch {}: {}",
                self.model, v["error"]
            )),
            None => Err(format!("the box could not fetch {}", self.model)),
        }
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
        call.arg(format!("{}{path}", self.base_url))
            .stderr(std::process::Stdio::null())
            .stdin(std::process::Stdio::null());
        let out = call.output().ok()?;
        if !out.status.success() || out.stdout.len() > 1024 * 1024 {
            return None;
        }
        serde_json::from_slice(&out.stdout).ok()
    }

    /// `POST /v1/chat/completions`, streamed. Raw HTTP via `curl`; no
    /// key. `say` gets progress steps; `thinking` accumulates reasoning.
    /// `tools` are native OpenAI function defs; `enable_tools` stays
    /// false server-side so nothing calls out.
    pub fn chat(
        &self,
        system: &str,
        user: &str,
        tools: &[Value],
        say: &dyn Fn(&str),
    ) -> Result<Reply, String> {
        self.chat_messages(
            vec![
                json!({"role":"system","content":system}),
                json!({"role":"user","content":user}),
            ],
            tools,
            say,
        )
    }

    /// One round with the whole message list, so a caller can append the
    /// assistant's `tool_calls` and the `role: "tool"` answers and ask
    /// again. A model without tools never sees a `tools` field.
    pub fn chat_messages(
        &self,
        messages: Vec<Value>,
        tools: &[Value],
        say: &dyn Fn(&str),
    ) -> Result<Reply, String> {
        let mut acc = Reply::default();
        // A thin native-tool-calling call over the self-hosted endpoint.
        // Any native tool calls are returned to the caller to execute
        // locally; nothing is invented, nothing routes to a hosted tool.
        let round = self.round(&messages, tools, &mut acc, say)?;
        acc.tool_calls = round.tool_calls;
        Ok(acc)
    }

    fn round(
        &self,
        messages: &[Value],
        tools: &[Value],
        acc: &mut Reply,
        say: &dyn Fn(&str),
    ) -> Result<Reply, String> {
        let caps = self.capabilities();
        let body = request_body(&self.model, messages, tools, self.tools && caps.tools, caps);
        let url = format!("{}/v1/chat/completions", self.base_url);
        let mut call = std::process::Command::new("curl");
        call.arg("-fsSN")
            .arg("--max-time")
            .arg("1700")
            .arg("-X")
            .arg("POST")
            .arg("-H")
            .arg("Content-Type: application/json")
            .arg("-H")
            .arg("Accept: text/event-stream")
            .arg("-d")
            .arg(serde_json::to_string(&body).unwrap_or_default())
            .arg(&url)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .stdin(std::process::Stdio::null());
        let mut child = call
            .spawn()
            .map_err(|e| format!("the box's model did not answer: {e}"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "no stream from the box's model".to_string())?;
        let reader = BufReader::new(stdout);
        let mut round = Reply::default();
        // `take()` already posted the opening "is thinking" line; repeating
        // it here would leave the room with two status lines on one ask.
        let mut thinking_open = false;
        for line in reader.lines() {
            let line = line.map_err(|e| format!("reading the model's stream: {e}"))?;
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data.is_empty() {
                continue;
            }
            if data == "[DONE]" {
                break;
            }
            let Ok(chunk) = serde_json::from_str::<Value>(data) else {
                continue;
            };
            if let Some(err) = chunk.get("error") {
                let _ = child.kill();
                return Err(format!("the box's model failed: {err}"));
            }
            let Some(choice) = chunk["choices"].as_array().and_then(|c| c.first()) else {
                continue;
            };
            let delta = &choice["delta"];
            // thinking trace: OpenAI `reasoning_content`, or `reasoning`.
            let think = delta["reasoning_content"]
                .as_str()
                .or_else(|| delta["reasoning"].as_str())
                .or_else(|| choice["reasoning_content"].as_str());
            if let Some(t) = think {
                if !thinking_open {
                    say("is thinking through it");
                    thinking_open = true;
                }
                round.thinking.push_str(t);
                acc.thinking.push_str(t);
            }
            if let Some(c) = delta["content"].as_str() {
                if !round.answer.is_empty() || !c.is_empty() {
                    say("is writing");
                }
                round.answer.push_str(c);
                acc.answer.push_str(c);
            }
            // native tool calls streamed in pieces:
            if let Some(calls) = delta["tool_calls"].as_array() {
                for call in calls {
                    let idx = call["index"].as_u64().unwrap_or(0) as usize;
                    while round.tool_calls.len() <= idx {
                        round.tool_calls.push(ToolCall {
                            id: String::new(),
                            name: String::new(),
                            arguments: String::new(),
                        });
                    }
                    let slot = &mut round.tool_calls[idx];
                    if let Some(id) = call["id"].as_str() {
                        slot.id.push_str(id);
                    }
                    if let Some(name) = call["function"]["name"].as_str() {
                        slot.name.push_str(name);
                    }
                    if let Some(a) = call["function"]["arguments"].as_str() {
                        slot.arguments.push_str(a);
                    }
                }
            }
        }
        let status = child
            .wait()
            .map_err(|e| format!("waiting on the box's model: {e}"))?;
        if !status.success() {
            return Err(format!("the box's model answered {status}"));
        }
        Ok(round)
    }
}

/// What Ollama says a model can do (`/api/show` `capabilities`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub tools: bool,
    pub thinking: bool,
}

impl Capabilities {
    fn from_list(list: &[Value]) -> Self {
        let has = |name: &str| list.iter().any(|c| c.as_str() == Some(name));
        Self {
            tools: has("tools"),
            thinking: has("thinking"),
        }
    }
}

/// The Unsloth repository names assistants were saved with, as Ollama tags.
const LEGACY_MODELS: &[(&str, &str)] = &[
    ("unsloth/gemma-3-270m-it-GGUF", "gemma3:270m"),
    ("unsloth/Qwen3.5-0.8B-GGUF", "qwen3.5:0.8b"),
    ("unsloth/Qwen3.5-2B-GGUF", "qwen3.5:2b"),
    ("unsloth/gemma-3-1b-it-GGUF", "gemma3:1b"),
    (
        "unsloth/DeepSeek-R1-Distill-Qwen-1.5B-GGUF",
        "deepseek-r1:1.5b",
    ),
    ("unsloth/Qwen3.5-4B-GGUF", "qwen3.5:4b"),
];

/// The Ollama tag for a saved model name: an old Unsloth repository
/// becomes the model it stood for, anything else is kept as written.
pub fn ollama_model(saved: &str) -> String {
    let saved = saved.trim();
    LEGACY_MODELS
        .iter()
        .find(|(old, _)| *old == saved)
        .map_or(saved, |(_, new)| new)
        .to_string()
}

/// Whether two Ollama names are one model: `name` and `name:latest` are.
fn same_model(a: &str, b: &str) -> bool {
    let norm = |n: &str| {
        if n.contains(':') {
            n.to_string()
        } else {
            format!("{n}:latest")
        }
    };
    norm(a) == norm(b)
}

/// The streamed chat request: tools and reasoning only for a model that
/// has them, and nothing Ollama would refuse.
pub fn request_body(
    model: &str,
    messages: &[Value],
    tools: &[Value],
    send_tools: bool,
    caps: Capabilities,
) -> Value {
    let mut body = json!({ "model": model, "stream": true, "messages": messages });
    if caps.thinking {
        body["reasoning_effort"] = json!("medium");
    }
    if send_tools && !tools.is_empty() {
        body["tools"] = json!(tools);
        body["tool_choice"] = json!("auto");
    }
    body
}

/// The native tools the model may ask for: the box's own graded search,
/// one function per tool of each enabled registered MCP, and the small
/// read-only view of installed services, Tag config and skills.
pub fn local_tools() -> Vec<Value> {
    local_tools_for(&crate::tag::mcps::load())
}

/// [`local_tools`] against one registry, so a turn can use the same
/// allowlist it will dispatch from. One MCP's bad `tools/list` costs only
/// that MCP its tools; it never fails the turn.
pub fn local_tools_for(registry: &crate::tag::mcps::Registry) -> Vec<Value> {
    let mut out = vec![json!({
        "type": "function",
        "function": {
            "name": "losos_search",
            "description": "Search this box's own files, repositories, mail and rooms, graded by confidentiality. Nothing leaves the box.",
            "parameters": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "what to look for" }
                },
                "required": ["query"]
            }
        }
    })];
    for entry in &registry.entries {
        if !entry.enabled {
            continue;
        }
        match crate::tag::mcps::list_tools(entry) {
            Ok(list) => {
                for tool in &list {
                    if let Some(function) = openai_function(&entry.slug, tool) {
                        out.push(function);
                    }
                }
            }
            Err(why) => tracing::warn!(mcp = %entry.slug, error = %why, "an MCP listed no tools"),
        }
    }
    out.extend(read_only_tools());
    out
}

/// The non-server store features Unsloth can look at. Installed records
/// belong to the store backend; the adapter there tolerates an absent
/// file. Tag config is the person's own view of the bots and areas.
/// A skill is *prose*: instructions an ask names, not an executable
/// verb. Listing its name and text as data keeps it from becoming a
/// tool the model could call on its own.
fn read_only_tools() -> Vec<Value> {
    let tool = |name: &str, description: &str| {
        json!({
            "type": "function",
            "function": {
                "name": name,
                "description": description,
                "parameters": { "type": "object", "properties": {} },
            }
        })
    };
    vec![
        tool("store_installed_services", "List the services installed from this box's store, with their names and sources. Read-only; settings that may hold secrets are left out."),
        tool("tag_config", "List this person's Tag areas, bots and their MCP grants, and the clearance they read at. Read-only."),
        tool("skill_list", "List the skills an ask may name, with their instructions. A skill is prose, not a callable tool: it says how to go about an ask and never widens clearance."),
    ]
}

/// A namespaced function name: the slug cannot contain `_`, so the first
/// `__` after the prefix is the only boundary between server and tool.
pub fn mcp_tool_name(slug: &str, tool: &str) -> String {
    format!("{MCP_PREFIX}{slug}__{tool}")
}

/// The reverse of [`mcp_tool_name`], for dispatch.
pub fn split_mcp_tool(name: &str) -> Option<(String, String)> {
    let rest = name.strip_prefix(MCP_PREFIX)?;
    let at = rest.find("__")?;
    let (slug, tool) = (&rest[..at], &rest[at + 2..]);
    if crate::tag::validate_slug(slug, "an MCP's slug").is_err()
        || tool.is_empty()
        || tool.chars().count() > 128
        || crate::tag::mcps::has_control(tool)
    {
        return None;
    }
    Some((slug.to_string(), tool.to_string()))
}

/// One MCP tool's `tools/list` schema as an OpenAI function definition.
/// The description and schema are bounded, control-free data from an
/// untrusted server; nothing here is rendered as HTML or run.
pub fn openai_function(slug: &str, tool: &Value) -> Option<Value> {
    let name = tool.get("name")?.as_str()?;
    let full = mcp_tool_name(slug, name);
    if full.chars().count() > MAX_TOOL_NAME_CHARS || split_mcp_tool(&full).is_none() {
        return None;
    }
    let description = crate::tag::mcps::clean_string(
        tool.get("description")
            .and_then(Value::as_str)
            .unwrap_or(""),
        1_000,
    );
    let description = if description.trim().is_empty() {
        format!("A tool from the {slug} MCP server.")
    } else {
        description
    };
    let parameters = match tool.get("inputSchema") {
        Some(schema) if schema.is_object() => schema.clone(),
        _ => json!({ "type": "object", "properties": {} }),
    };
    Some(json!({
        "type": "function",
        "function": { "name": full, "description": description, "parameters": parameters },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_only() {
        assert!(is_loopback("http://127.0.0.1:11434"));
        assert!(is_loopback("http://localhost:9000"));
        assert!(is_loopback("http://127.0.0.1"));
        assert!(!is_loopback("http://api.unsloth.ai"));
        assert!(!is_loopback("https://example.com"));
        assert!(!is_loopback("http://192.168.1.5:8888"));
    }

    #[test]
    fn the_fallback_model_matches_the_box_default() {
        // Must stay in lock-step with `losos.tag.model` in modules/options.nix.
        assert_eq!(DEFAULT_MODEL, "qwen3.5:0.8b");
    }

    #[test]
    fn refuses_hosted_endpoint() {
        assert!(Unsloth::new("http://api.unsloth.ai", "x").is_err());
        assert!(Unsloth::new("https://example.com/v1", "x").is_err());
        assert!(Unsloth::new("http://127.0.0.1:11434", "x").is_ok());
    }

    #[test]
    fn no_key_and_keyless_default() {
        let u = Unsloth::new("http://127.0.0.1:11434", "").unwrap();
        assert_eq!(u.model, DEFAULT_MODEL);
    }

    #[test]
    fn a_model_without_tools_never_receives_a_tools_field() {
        let mut u = Unsloth::new("http://127.0.0.1:11434", "small").unwrap();
        u.tools = false;
        assert!(!u.supports_tools());
        // `chat` cannot reach an endpoint here; the guard is the field
        // the body builder reads, so check it directly.
        assert!(!u.tools && local_tools().len() > 1);
    }

    #[test]
    fn old_unsloth_names_read_as_ollama_tags() {
        assert_eq!(ollama_model("unsloth/Qwen3.5-2B-GGUF"), "qwen3.5:2b");
        assert_eq!(ollama_model(" gemma3:1b "), "gemma3:1b");
        let u = Unsloth::new("http://127.0.0.1:11434", "unsloth/gemma-3-1b-it-GGUF").unwrap();
        assert_eq!(u.model, "gemma3:1b");
        assert!(same_model("qwen3.5:0.8b", "qwen3.5:0.8b"));
        assert!(same_model("tiny", "tiny:latest"));
        assert!(!same_model("gemma3:1b", "gemma3:4b"));
    }

    #[test]
    fn the_request_carries_only_what_the_model_has() {
        let messages = [json!({"role":"user","content":"hi"})];
        let tools = [json!({"type":"function"})];
        let both = Capabilities {
            tools: true,
            thinking: true,
        };
        let none = Capabilities {
            tools: false,
            thinking: false,
        };
        let full = request_body("m", &messages, &tools, true, both);
        assert_eq!(full["tool_choice"], "auto");
        assert_eq!(full["reasoning_effort"], "medium");
        let bare = request_body("m", &messages, &tools, false, none);
        assert!(bare.get("tools").is_none() && bare.get("reasoning_effort").is_none());
        assert!(bare.get("enable_tools").is_none() && bare.get("enable_thinking").is_none());
    }

    #[test]
    fn tool_names_are_namespaced_and_split_back() {
        assert_eq!(mcp_tool_name("files", "read"), "mcp__files__read");
        assert_eq!(
            split_mcp_tool("mcp__files__nested__tool"),
            Some(("files".into(), "nested__tool".into()))
        );
        assert_eq!(split_mcp_tool("losos_search"), None);
        assert_eq!(split_mcp_tool("mcp__Bad__x"), None);
    }

    #[test]
    fn an_mcp_schema_becomes_one_openai_function() {
        let schema = json!({
            "name": "echo", "description": "Say it back",
            "inputSchema": { "type": "object", "properties": { "text": { "type": "string" } } },
        });
        let function = openai_function("fake", &schema).unwrap();
        assert_eq!(function["type"], "function");
        assert_eq!(function["function"]["name"], "mcp__fake__echo");
        assert_eq!(function["function"]["description"], "Say it back");
        assert_eq!(function["function"]["parameters"]["type"], "object");
        assert!(openai_function("fake", &json!({"name": ""})).is_none());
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

    #[test]
    fn a_missing_model_is_pulled_once_and_a_held_one_is_not() {
        let (base, seen) = fake_ollama(vec![
            ("/api/tags", r#"{"models":[{"name":"gemma3:1b"}]}"#.into()),
            ("/api/pull", r#"{"status":"success"}"#.into()),
        ]);
        let held = Unsloth::new(&base, "gemma3:1b").unwrap();
        assert_eq!(held.has_model(), Some(true));
        held.ensure_model(&|_| {}).unwrap();
        assert!(!seen.lock().unwrap().iter().any(|p| p == "/api/pull"));
        let missing = Unsloth::new(&base, "qwen3.5:2b").unwrap();
        assert_eq!(missing.has_model(), Some(false));
        let said = std::cell::RefCell::new(Vec::new());
        missing
            .ensure_model(&|s| said.borrow_mut().push(s.to_string()))
            .unwrap();
        assert_eq!(
            seen.lock()
                .unwrap()
                .iter()
                .filter(|p| *p == "/api/pull")
                .count(),
            1
        );
        assert_eq!(said.borrow().len(), 1);
    }

    #[test]
    fn a_refused_pull_is_the_asks_error() {
        let (base, _) = fake_ollama(vec![
            ("/api/tags", r#"{"models":[]}"#.into()),
            (
                "/api/pull",
                r#"{"error":"pull model manifest: file does not exist"}"#.into(),
            ),
        ]);
        let err = Unsloth::new(&base, "nope:1b")
            .unwrap()
            .ensure_model(&|_| {})
            .unwrap_err();
        assert!(err.contains("nope:1b"), "{err}");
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
}
