//! Model heads that answer what a test tells them.

use super::*;

/// What a fake head says about the next request.
#[derive(Clone, losos_fields::Fields)]
#[fields(set)]
pub(super) struct Script {
    healthy: bool,
    /// Answer tokens reported, `None` for as many as were asked for.
    tokens_out: Option<u64>,
    /// Prompt tokens reported over what the tokenizer counted.
    extra_in: u64,
    fail: bool,
    /// Before every answer to the head's routes.
    delay: Duration,
    /// Before an answer to a chat only.
    answer_delay: Duration,
}

#[derive(losos_fields::Fields)]
#[fields(get(started, stopped))]
pub(super) struct FakeHeads {
    script: StdMutex<Script>,
    started: StdMutex<Vec<(String, HeadSpec)>>,
    stopped: StdMutex<Vec<String>>,
}

impl FakeHeads {
    pub(super) fn new() -> Self {
        Self {
            script: StdMutex::new(Script {
                healthy: true,
                tokens_out: None,
                extra_in: 0,
                fail: false,
                delay: Duration::ZERO,
                answer_delay: Duration::ZERO,
            }),
            started: StdMutex::new(Vec::new()),
            stopped: StdMutex::new(Vec::new()),
        }
    }
    pub(super) fn set(&self, f: impl FnOnce(&mut Script)) {
        f(&mut self.script.lock().unwrap());
    }
}

impl Heads for FakeHeads {
    fn start<'a>(&'a self, group: &'a str, spec: &'a HeadSpec) -> HeadFuture<'a, ()> {
        self.started
            .lock()
            .unwrap()
            .push((group.to_string(), spec.clone()));
        Box::pin(async { Ok(()) })
    }
    fn stop<'a>(&'a self, group: &'a str) -> HeadFuture<'a, ()> {
        self.stopped.lock().unwrap().push(group.to_string());
        Box::pin(async { Ok(()) })
    }
    fn request<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
        path: &'a str,
        body: Option<Vec<u8>>,
        _: Duration,
    ) -> HeadFuture<'a, (u16, Vec<u8>)> {
        let s = self.script.lock().unwrap().clone();
        Box::pin(async move {
            tokio::time::sleep(s.delay).await;
            if path == "/v1/chat/completions" {
                tokio::time::sleep(s.answer_delay).await;
            }
            let body: Value = body.map_or(Value::Null, |b| serde_json::from_slice(&b).unwrap());
            let reply = match path {
                "/health" if s.healthy => json!({"status": "ok"}),
                "/health" => return Err("down".into()),
                "/apply-template" => {
                    let text: String = body["messages"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|m| m["content"].as_str().unwrap().to_string())
                        .collect();
                    json!({ "prompt": format!("<s>{text}") })
                }
                // One token per character.
                "/tokenize" => json!({
                    "tokens": vec![1; body["content"].as_str().unwrap().chars().count()]
                }),
                "/v1/chat/completions" if s.fail => return Ok((500, b"{}".to_vec())),
                "/v1/chat/completions" => {
                    let text: usize = body["messages"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|m| m["content"].as_str().unwrap().chars().count())
                        .sum();
                    let max = body["max_tokens"].as_u64().unwrap();
                    json!({
                        "choices": [{"message": {"content": "Once upon a time"}, "finish_reason": "length"}],
                        "usage": {
                            "prompt_tokens": text as u64 + 3 + s.extra_in,
                            "completion_tokens": s.tokens_out.unwrap_or(max),
                        }
                    })
                }
                _ => return Ok((404, Vec::new())),
            };
            Ok((200, serde_json::to_vec(&reply).unwrap()))
        })
    }
}
