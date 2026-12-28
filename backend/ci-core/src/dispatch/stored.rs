//! An event as a run keeps it, so that the run can be planned further and
//! started again.

use crate::workflow::Event;
use alloc::string::{String, ToString};
use serde_json::{json, Value};

/// The JSON of an event in a run's row.
pub struct StoredEvent;

impl StoredEvent {
    /// The string under `key`, empty when there is none.
    pub(super) fn text(event: &Value, key: &str) -> String {
        event
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    }

    #[must_use]
    pub fn write(event: &Event) -> Value {
        match event {
            Event::Push {
                r#ref,
                before,
                after,
                pusher,
            } => {
                json!({ "kind": "push", "ref": r#ref, "before": before, "after": after, "pusher": pusher })
            }
            Event::Dispatch { r#ref, sha, actor } => {
                json!({ "kind": "workflow_dispatch", "ref": r#ref, "sha": sha, "actor": actor })
            }
        }
    }

    #[must_use]
    pub fn read(event: &Value) -> Option<Event> {
        let text = |key: &str| Self::text(event, key);
        Some(match event.get("kind")?.as_str()? {
            "push" => Event::Push {
                r#ref: text("ref"),
                before: text("before"),
                after: text("after"),
                pusher: text("pusher"),
            },
            "workflow_dispatch" => Event::Dispatch {
                r#ref: text("ref"),
                sha: text("sha"),
                actor: text("actor"),
            },
            _ => return None,
        })
    }

    /// Whether the run was saved before the upgrade that left pull requests
    /// to LosOS Repos.
    #[must_use]
    pub fn is_pull_request(event: &Value) -> bool {
        event.get("kind").and_then(Value::as_str) == Some("pull_request")
    }

    /// The event for a run started again by `actor`. A push stays its
    /// pusher's.
    #[must_use]
    pub fn again(event: Event, actor: &str) -> Event {
        match event {
            Event::Dispatch { r#ref, sha, .. } => Event::Dispatch {
                r#ref,
                sha,
                actor: actor.to_string(),
            },
            push @ Event::Push { .. } => push,
        }
    }
}
