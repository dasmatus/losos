//! An event as LosOS Repos sends it.

use super::StoredEvent;
use crate::workflow::Event;
use alloc::string::String;
use serde_json::Value;

/// The parsed event LosOS Repos sends (`losos_ctl::forge::events`).
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, take(event), build)]
pub struct Incoming {
    owner: String,
    repo: String,
    private: bool,
    event: Event,
}

impl Incoming {
    /// Read one event body. `None` for anything Mesh CI does not run on:
    /// only a push of a commit starts runs, not the end of a branch.
    #[must_use]
    pub fn read(body: &Value) -> Option<Incoming> {
        if body.get("kind")?.as_str()? != "push" {
            return None;
        }
        let event = StoredEvent::read(body)?;
        if !Self::is_commit(event.sha()) {
            return None;
        }
        let (owner, repo) = (
            StoredEvent::text(body, "owner"),
            StoredEvent::text(body, "repo"),
        );
        if owner.is_empty() || repo.is_empty() {
            return None;
        }
        Some(Incoming {
            owner,
            repo,
            private: body.get("private").and_then(Value::as_bool).unwrap_or(true),
            event,
        })
    }

    /// Whether `sha` is a full commit id. All zeros stands for no commit.
    fn is_commit(sha: &str) -> bool {
        sha.len() == 40
            && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
            && sha.bytes().any(|byte| byte != b'0')
    }
}
