//! The box's call to its edge for one T3 Code environment operation.

use super::wire::Reply;
use crate::ci::net::{Edge, EdgeConfig};
use losos_ci_core::edge::Answer as EdgeAnswer;
use serde_json::Value;

/// One environment call's refusal and the status the page reads.
pub(crate) struct T3EnvError {
    status: u16,
    message: String,
}

impl T3EnvError {
    pub(super) fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// The HTTP status to answer with.
    pub(crate) fn status(&self) -> u16 {
        self.status
    }

    /// The words the page reads.
    pub(crate) fn message(&self) -> &str {
        &self.message
    }
}

pub(super) struct T3EnvEdge;

impl T3EnvEdge {
    /// Ask the edge to run one operation, or say why the box cannot.
    pub(super) fn post(
        host: Option<&str>,
        key: Option<&str>,
        ask: &Value,
        wait: u32,
    ) -> Result<Reply, T3EnvError> {
        if std::env::var("LOSOS_T3CODE").ok().as_deref() != Some("1") {
            return Err(T3EnvError::new(409, "T3 Code is off on this box"));
        }
        let config = EdgeConfig::of_lososd();
        if config.url().is_none() {
            return Err(T3EnvError::new(503, "no edge in reach"));
        }
        let payload = serde_json::json!({"box": host, "key": key, "ask": ask});
        let answer = Edge::new(config)
            .post("/t3code/env", payload, wait)
            .map_err(|error| {
                tracing::warn!(error = %error, "the edge did not answer a T3 Code environment call");
                T3EnvError::new(502, "the edge did not answer")
            })?;
        Self::read(&answer)
    }

    fn read(answer: &EdgeAnswer) -> Result<Reply, T3EnvError> {
        let code = answer.code();
        match code {
            200 => serde_json::from_slice(answer.body()).map_err(|error| {
                tracing::warn!(error = %error, "the edge gave an unreadable T3 Code environment answer");
                T3EnvError::new(502, "the edge gave an answer that is not T3 Code")
            }),
            404 => Err(T3EnvError::new(
                404,
                "the edge does not host T3 Code for this box",
            )),
            400 | 502 | 503 | 504 => Err(T3EnvError::new(code, Self::words(answer.body()))),
            _ => {
                tracing::warn!(status = code, "the edge gave an unexpected T3 Code status");
                Err(T3EnvError::new(502, format!("the edge answered {code}")))
            }
        }
    }

    fn words(body: &[u8]) -> String {
        let said = serde_json::from_slice::<Value>(body).ok();
        let error = said.as_ref().and_then(|value| {
            value
                .get("error")
                .and_then(Value::as_str)
                .or_else(|| value.as_str())
        });
        if let Some(words) = error.filter(|words| !words.is_empty()) {
            return words.to_string();
        }
        let text = String::from_utf8_lossy(body);
        let text = text.trim();
        if text.is_empty() {
            "the edge refused the T3 Code call".to_string()
        } else {
            text.to_string()
        }
    }

    pub(super) fn misplaced() -> T3EnvError {
        tracing::warn!("the edge answered a different T3 Code operation");
        T3EnvError::new(502, "the edge answered a different T3 Code operation")
    }
}
