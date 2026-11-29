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
//! [`DEFAULT_MODEL`]. [`DEFAULT_MODEL`] is the top of whichllm's
//! best-TPS self-hostable Unsloth ranking (see
//! `docs/tag-unsloth.md`); the per-bot picker lists that ranking,
//! highest tokens-per-second first.

use std::io::{BufRead, BufReader};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The built-in `@LosOS` bot's default model, and the box-wide fallback.
/// Top of whichllm's best-TPS self-hostable Unsloth shortlist, measured
/// CPU-only; self-hosted here on our own infra. `Q3_K_M` quant.
pub const DEFAULT_MODEL: &str = "unsloth/Qwen3.5-0.8B-GGUF";

/// The quant file the default model pulls; recorded for reproducibility.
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
}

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
        Ok(Self { base_url, model })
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
        let messages = vec![
            json!({"role":"system","content":system}),
            json!({"role":"user","content":user}),
        ];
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
        if !tools.is_empty() {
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

/// The native local tools the box offers the model. Search/browser are
/// NOT re-added as custom tooling; queries stay local. `losos_search`
/// runs the box's own graded search at the asker's clearance.
pub fn local_tools() -> Vec<Value> {
    vec![json!({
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
    })]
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
}
