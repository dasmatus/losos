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
        json!({ "from": from.name, "to": to.name, "category": to.category })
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
            "kind": mention.kind,
            "repo": format!("{owner}/{name}"),
            "target": mention.target,
            "title": mention.title,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tracker::Category;
    use alloc::string::ToString;

    #[test]
    fn each_detail_keeps_its_keys_in_order() {
        assert_eq!(
            Detail::moved(None::<i64>, Some(3)).to_string(),
            r#"{"from":null,"to":3}"#
        );
        assert_eq!(
            Detail::priority(0, 1).to_string(),
            r#"{"from":"none","to":"urgent"}"#
        );
        let state = |name: &str, category| WorkflowState {
            id: 1,
            project_id: 1,
            name: name.into(),
            category,
            color: String::new(),
            position: 0,
        };
        let (todo, done) = (
            state("Todo", Category::Unstarted),
            state("Shipped", Category::Done),
        );
        assert_eq!(
            Detail::state(&todo, &done).to_string(),
            r#"{"from":"Todo","to":"Shipped","category":"done"}"#
        );
        let mention = Mention {
            kind: "pull",
            target: "7",
            title: "Fix",
            closes: true,
        };
        assert_eq!(
            Detail::link(&mention, "eva", "site").to_string(),
            r#"{"kind":"pull","repo":"eva/site","target":"7","title":"Fix"}"#
        );
    }

    #[test]
    fn a_long_comment_is_kept_short() {
        let detail = Detail::comment(4, &"ž".repeat(200));
        assert_eq!(detail["comment"], 4);
        assert_eq!(detail["excerpt"], "ž".repeat(140));
    }
}
