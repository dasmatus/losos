//! What the box's edge says of the T3 Code it hosts (`losos.t3code`):
//! the registrar's `POST /t3code`, asked with this box's token. The page
//! never sees the token, and an edge that hosts none is no error.

use crate::ci::net::{Edge, EdgeConfig};
use losos_ci_core::edge::Answer;
use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Why there is nothing of T3 Code to show although the option is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Reason {
    /// The box reaches no edge.
    NoEdge,
    /// The edge runs no T3 Code, or its operator did not list this box.
    NotHosted,
    /// The edge does not answer, or not with what was asked.
    NoAnswer,
}

/// The answer of `GET /api/t3code/edge`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct T3Edge {
    enabled: bool,
    hosted: bool,
    reason: Option<Reason>,
    state: Option<State>,
    code: Option<String>,
    url: Option<String>,
    sessions: u32,
}

/// The registrar's answer, `edge/registrar/src/t3code/status.rs`.
#[derive(Debug, Deserialize)]
struct Said {
    state: String,
    code: Option<String>,
    #[serde(rename = "box")]
    share: Share,
}

#[derive(Debug, Deserialize)]
struct Share {
    sessions: u32,
}

impl T3Edge {
    /// Ask the edge in use now, unless the option is off.
    pub(crate) fn ask() -> Self {
        let var = |name: &str| std::env::var(name).unwrap_or_default();
        if var("LOSOS_T3CODE") != "1" {
            return Self::default();
        }
        let config = EdgeConfig::of_lososd();
        if config.url().is_none() {
            return Self::without(Reason::NoEdge);
        }
        Self::read(&Edge::new(config).post("/t3code", json!({}), 8))
    }

    fn read(answer: &anyhow::Result<Answer>) -> Self {
        let why = match answer {
            Ok(answer) if answer.code() == 404 => return Self::without(Reason::NotHosted),
            Ok(answer) if answer.code() == 200 => match serde_json::from_slice(answer.body()) {
                Ok(said) => return Self::hosted(said),
                Err(error) => error.to_string(),
            },
            Ok(answer) => format!("status {}", answer.code()),
            Err(error) => format!("{error:#}"),
        };
        tracing::warn!("the edge did not say how its T3 Code stands: {why}");
        Self::without(Reason::NoAnswer)
    }

    fn without(reason: Reason) -> Self {
        Self {
            enabled: true,
            reason: Some(reason),
            ..Self::default()
        }
    }

    /// In the words `GET /api/t3code` has for a copy. The address is made
    /// here from a code of the known shape: a link from the edge would be
    /// shown as T3's own.
    fn hosted(said: Said) -> Self {
        let state = match said.state.as_str() {
            "waiting" => State::Waiting,
            "connected" => State::Ready,
            "failed" => State::Failed,
            _ => State::Starting,
        };
        let waits = state == State::Waiting;
        let code = said.code.filter(|code| waits && Self::is_code(code));
        let url = code
            .as_ref()
            .map(|code| format!("https://accounts.t3.codes/device?user_code={code}"));
        Self {
            enabled: true,
            hosted: true,
            reason: None,
            state: Some(state),
            code,
            url,
            sessions: said.share.sessions,
        }
    }

    /// `BGBW-THGW`: two groups of four capitals or digits.
    fn is_code(text: &str) -> bool {
        let known = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit();
        let group = |part: &str| part.len() == 4 && part.bytes().all(known);
        text.split_once('-')
            .is_some_and(|(first, second)| group(first) && group(second))
    }
}

#[cfg(test)]
mod tests;
