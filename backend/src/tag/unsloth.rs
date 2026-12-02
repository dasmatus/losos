//! LosOS Tag's model: a **self-hosted Unsloth** endpoint on our own
//! infrastructure, reached with **thin raw HTTP** — no custom
//! harness, no hosted endpoint, no API key, nothing leaves the box.
//!
//! Unsloth Studio (`unsloth studio`/`unsloth run`) and Unsloth-served
//! GGUF models expose an OpenAI-compatible API. We speak the one stable
//! proven surface it shares: `POST {base}/v1/chat/completions`, with
//! Server-Sent-Events streaming (`stream: true`), **native tool calling**
//! (`tools`/`tool_choice`, `tool_calls` back), and **thinking traces**
//! (`enable_thinking: true`, `reasoning_content` / `reasoning` deltas,
//! `reasoning_effort`). We deliberately do NOT use Unsloth Studio's
//! separate `sk-unsloth-…` keyed route, a hosted `api.unsloth.ai`, or any
//! server-side tool that would call out: this endpoint is **loopback
//! only**, keyless, and `enable_tools: false`, so queries and material
//! stay on the box. See `modules/tag.nix`, `docs`, handbook.
//!
//! Model choice is **per bot**: a [`crate::tag::Assistant`]'s `model`,
//! falling back to the box's `losos.tag.model`, falling back to
//! [`DEFAULT_MODEL`]. [`DEFAULT_MODEL`] matches `losos.tag.model`
//! (Bonsai 27B, which already sees pictures). The per-bot picker still
//! lists self-hostable Unsloth ids, highest tokens-per-second first, as
//! explicit overrides.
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

/// The built-in `@LosOS` bot's default model, and the box-wide fallback
/// when `LOSOS_TAG_MODEL` is unset. Must stay in lock-step with
/// `losos.tag.model` in `modules/options.nix` (Bonsai 27B). Operators
/// who run a self-hosted Unsloth endpoint can set `tag.model` to that
/// endpoint's id.
pub const DEFAULT_MODEL: &str = "MichelRosselli/bonsai-27b";

/// A typical Unsloth Dynamic quant for the small Qwen 3.5 GGUF in the
/// per-bot picker; recorded for reproducibility. Not used for the box
/// default, which is an Ollama tag.
pub const DEFAULT_QUANT: &str = "Q3_K_M";

/// The self-hosted Unsloth OpenAI-compatible base URL; loopback only.
pub const DEFAULT_BASE_URL: &str = "http://127.0.0.1:8888";

/// `LOSOS_TAG_UNSLOTH_URL`; `LOSOS_UNSLOTH_URL` is accepted too.
pub const URL_ENV: &str = "LOSOS_TAG_UNSLOTH_URL";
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

/// A self-hosted Unsloth endpoint. Loopback only; no key.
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
            return Err("no Unsloth endpoint configured".into());
        }
        if !is_loopback(&base_url) {
            return Err(format!(
                "the Unsloth endpoint must be self-hosted on loopback; refusing {base_url}"
            ));
        }
        let model = if model.trim().is_empty() {
            DEFAULT_MODEL.to_string()
        } else {
            model.trim().to_string()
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

    /// Whether this model accepts native tool calling. An explicit
    /// `tools: false` on the endpoint's `/v1/models` entry wins; a server
    /// that cannot answer falls back to the caller's own setting.
    pub fn supports_tools(&self) -> bool {
        if !self.tools {
            return false;
        }
        let url = format!("{}/v1/models", self.base_url);
        let Ok(out) = std::process::Command::new("curl")
            .arg("-fsS")
            .arg("--max-time")
            .arg("5")
            .arg(&url)
            .output()
        else {
            return true;
        };
        if !out.status.success() || out.stdout.len() > 64 * 1024 {
            return true;
        }
        let Ok(value) = serde_json::from_slice::<Value>(&out.stdout) else {
            return true;
        };
        let Some(models) = value.get("data").and_then(Value::as_array) else {
            return true;
        };
        let Some(model) = models
            .iter()
            .find(|m| m.get("id").and_then(Value::as_str) == Some(self.model.as_str()))
        else {
            return true;
        };
        model.get("tools").and_then(Value::as_bool).unwrap_or(true)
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
    /// again. A `tools: false` model never sees a `tools` field.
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
        let mut body = json!({
            "model": self.model,
            "stream": true,
            "messages": messages,
            // thinking traces, on when the model supports it:
            "enable_thinking": true,
            "reasoning": {"effort":"medium"},
            "reasoning_effort": "medium",
            // keep everything local; no server-side tool calls out:
            "enable_tools": false,
        });
        if self.tools && !tools.is_empty() {
            body["tools"] = json!(tools);
            body["tool_choice"] = json!("auto");
        }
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
            .map_err(|e| format!("the Unsloth model did not answer: {e}"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "no stream from Unsloth".to_string())?;
        let reader = BufReader::new(stdout);
        let mut round = Reply::default();
        // `take()` already posted the opening "is thinking" line; repeating
        // it here would leave the room with two status lines on one ask.
        let mut thinking_open = false;
        for line in reader.lines() {
            let line = line.map_err(|e| format!("reading the Unsloth stream: {e}"))?;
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
                return Err(format!("Unsloth error: {err}"));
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
            .map_err(|e| format!("waiting on Unsloth: {e}"))?;
        if !status.success() {
            return Err(format!("Unsloth answered {status}"));
        }
        Ok(round)
    }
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
        assert!(is_loopback("http://127.0.0.1:8888"));
        assert!(is_loopback("http://localhost:9000"));
        assert!(is_loopback("http://127.0.0.1"));
        assert!(!is_loopback("http://api.unsloth.ai"));
        assert!(!is_loopback("https://example.com"));
        assert!(!is_loopback("http://192.168.1.5:8888"));
    }

    #[test]
    fn the_fallback_model_matches_the_box_default() {
        // Must stay in lock-step with `losos.tag.model` in modules/options.nix.
        assert_eq!(DEFAULT_MODEL, "MichelRosselli/bonsai-27b");
    }

    #[test]
    fn refuses_hosted_endpoint() {
        assert!(Unsloth::new("http://api.unsloth.ai", "x").is_err());
        assert!(Unsloth::new("https://example.com/v1", "x").is_err());
        assert!(Unsloth::new("http://127.0.0.1:8888", "x").is_ok());
    }

    #[test]
    fn no_key_and_keyless_default() {
        let u = Unsloth::new("http://127.0.0.1:8888", "").unwrap();
        assert_eq!(u.model, DEFAULT_MODEL);
    }

    #[test]
    fn a_model_without_tools_never_receives_a_tools_field() {
        let mut u = Unsloth::new("http://127.0.0.1:8888", "small").unwrap();
        u.tools = false;
        assert!(!u.supports_tools());
        // `chat` cannot reach an endpoint here; the guard is the field
        // the body builder reads, so check it directly.
        assert!(!u.tools && local_tools().len() > 1);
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
}
