//! What the box carries after a write: the slice of LosOS Tag's state that
//! holds the object the write named, asked for again rather than echoed.

use serde_json::{json, Value};

use crate::envelope::Outcome;
use crate::tools::Tool;

/// One write that went well, and LosOS Tag's state after it.
pub(crate) struct Written<'a> {
    pub(crate) tool: &'a Tool,
    pub(crate) args: &'a Value,
    pub(crate) answer: Value,
    pub(crate) state: &'a Value,
}

impl Written<'_> {
    /// The write's answer with the object as the box now carries it.
    pub(crate) fn outcome(self) -> Outcome {
        let (document, matched) = self.document();
        Outcome {
            answer: self.answer,
            document,
            matched,
        }
    }

    fn document(&self) -> (Value, bool) {
        match self.tool.name {
            // The receipt alone: the ask's id and its place in the queue.
            "tag_ask" => (json!({ "id": self.answer }), true),
            // The stopped ask, or its absence: a sweep may have it out.
            "tag_stop" => {
                let stopped = json!({ "status": "stopped-or-removed" });
                (self.found("jobs").unwrap_or(stopped), true)
            }
            "tag_area" => self.carried("areas"),
            "tag_assistant" => self.carried("assistants"),
            "tag_skill" => self.carried("skills"),
            "tag_clearance" => {
                let clearance = self.state.get("clearance").cloned();
                let known = clearance.is_some();
                (clearance.unwrap_or_else(|| json!({})), known)
            }
            _ => (json!({}), false),
        }
    }

    fn carried(&self, list: &str) -> (Value, bool) {
        let found = self.found(list);
        let matched = found.is_some();
        (found.unwrap_or_else(|| json!({})), matched)
    }

    /// The entry of the state's `list` the write's own keys name.
    fn found(&self, list: &str) -> Option<Value> {
        let keys: Vec<_> = self
            .tool
            .verify
            .iter()
            .filter_map(|name| Some((*name, self.args.get(*name)?)))
            .collect();
        Written::matched(self.state.get(list)?, &keys)
    }

    /// The entry of `list` that holds every key's value; the first one when
    /// no key is named.
    pub(crate) fn matched(list: &Value, keys: &[(&str, &Value)]) -> Option<Value> {
        let entry = list.as_array()?.iter().find(|entry| {
            keys.iter()
                .all(|(name, value)| entry.get(*name) == Some(*value))
        });
        entry.cloned()
    }
}
