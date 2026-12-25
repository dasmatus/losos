//! The end of a job: its post steps, its outputs and its state.

use super::commands::Masks;
use crate::expr::{Loose, Scope};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde_json::{json, Map, Value};

/// What a job came to.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// `success`, `failure` or `cancelled`.
    pub state: State,
    pub outputs: Map<String, Value>,
}

impl Outcome {
    #[must_use]
    pub fn state(cancelled: bool, failed: bool) -> State {
        if cancelled {
            State::Cancelled
        } else if failed {
            State::Failure
        } else {
            State::Success
        }
    }

    /// The job's `outputs`, from its steps, with no masked value in them.
    #[must_use]
    pub fn outputs(payload: &Value, scope: &Scope<'_>, masks: &Masks) -> Map<String, Value> {
        let declared = payload.get("outputs").and_then(Value::as_object);
        declared
            .into_iter()
            .flatten()
            .map(|(name, value)| {
                let value = scope
                    .interpolate(&Loose::to_text(value))
                    .unwrap_or_default();
                (name.clone(), json!(masks.hide(&value)))
            })
            .collect()
    }
}

/// What runs after the main steps: a JavaScript action's `post`.
pub struct Post {
    pub name: String,
    pub argv: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub condition: String,
    /// What the action saved for it.
    pub state: Map<String, Value>,
}

impl Post {
    /// The action's environment, with its saved state as `STATE_<name>`.
    #[must_use]
    pub fn full_env(&self) -> BTreeMap<String, String> {
        let mut env = self.env.clone();
        for (name, value) in &self.state {
            env.insert(format!("STATE_{name}"), Loose::to_text(value));
        }
        env
    }

    /// Whether it runs at all; a condition that does not evaluate lets it.
    #[must_use]
    pub fn runs(&self, scope: &Scope<'_>) -> bool {
        scope.condition(Some(&self.condition)).unwrap_or(true)
    }
}

#[cfg(test)]
mod tests;
