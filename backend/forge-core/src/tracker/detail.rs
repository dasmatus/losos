//! What an issue's history keeps of each thing done: the JSON of an
//! activity and of an inbox line.

use super::records::{Mention, WorkflowState};
use super::Priority;
use alloc::format;
use alloc::string::String;
use serde_json::{json, Value};

/// The `detail` of an activity, by what happened.
pub struct Detail;

impl Detail {
    /// A field that went from one value to another: a title, an assignee's
    /// login, a parent's key.
    #[must_use]
    pub fn moved(from: impl Into<Value>, to: impl Into<Value>) -> Value {
        json!({ "from": from.into(), "to": to.into() })
    }

    /// A priority, by its words.
    #[must_use]
    pub fn priority(from: i64, to: i64) -> Value {
        Self::moved(Priority::name(from), Priority::name(to))
    }

    /// A move in the workflow.
    #[must_use]
    pub fn state(from: &WorkflowState, to: &WorkflowState) -> Value {
        json!({ "from": from.name(), "to": to.name(), "category": to.category() })
    }

    /// A label put on or taken off.
    #[must_use]
    pub fn label(name: &str) -> Value {
        json!({ "label": name })
    }

    /// A comment: its id and its first 140 characters.
    #[must_use]
    pub fn comment(id: i64, body: &str) -> Value {
        let excerpt: String = body.chars().take(140).collect();
        json!({ "comment": id, "excerpt": excerpt })
    }

    /// A relation to the issue whose key is `other`.
    #[must_use]
    pub fn relation(kind: &str, other: &str) -> Value {
        json!({ "kind": kind, "other": other })
    }

    /// A commit or pull request of `owner/name` that names the issue.
    #[must_use]
    pub fn link(mention: &Mention<'_>, owner: &str, name: &str) -> Value {
        json!({
            "kind": mention.kind(),
            "repo": format!("{owner}/{name}"),
            "target": mention.target(),
            "title": mention.title(),
        })
    }
}

#[cfg(test)]
mod tests;
