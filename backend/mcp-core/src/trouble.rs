//! Why a call has no answer, in words for the agent.

use alloc::format;
use alloc::string::{String, ToString};

use losos_agents_core::Refusal;
use serde_json::{json, Value};

/// Why a call has no answer.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Trouble {
    /// Nothing was asked, or nobody answered.
    Unreached(String),
    /// The box refused, with its status and its own words.
    Refused { code: u16, answer: Value },
}

impl Trouble {
    /// The reason, as one sentence.
    pub(crate) fn sentence(&self) -> String {
        match self {
            Trouble::Unreached(why) => why.clone(),
            Trouble::Refused { code, answer } => Trouble::words(*code, answer),
        }
    }

    /// The box's own words of a refusal.
    pub(crate) fn words(code: u16, answer: &Value) -> String {
        let said = answer["error"].as_str();
        said.map_or_else(|| format!("HTTP {code}"), ToString::to_string)
    }

    /// What a person's grants stop, as the box itself says it.
    pub(crate) fn ungranted(refusal: &Refusal) -> Trouble {
        Trouble::Refused {
            code: 403,
            answer: json!({ "error": refusal.sentence(), "agents": true }),
        }
    }

    /// No answer, because of `why`. `write` is curl's exit code when the
    /// call was a write: one that was sent may have been done.
    pub(crate) fn silent(write: Option<i32>, why: &str) -> Trouble {
        let why: String = why.trim().chars().take(200).collect();
        // Out of time, no answer, and a connection cut while it sent or read.
        let warning = match write {
            Some(28 | 52 | 55 | 56) => {
                "; whether this was done is unknown, so check before trying again"
            }
            _ => "",
        };
        Trouble::Unreached(format!("the box did not answer: {why}{warning}"))
    }
}
