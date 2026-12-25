//! `on:`, and whether an event passes its filters.

use super::lists::Texts;
use super::Event;
use crate::expr::Loose;
use crate::glob::Glob;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use serde_json::Value;

/// One trigger of `on:` with its filters.
#[derive(Debug, Clone, Default, PartialEq, losos_fields::Fields)]
#[fields(get(event))]
pub struct Trigger {
    event: String,
    branches: Option<Vec<String>>,
    branches_ignore: Option<Vec<String>>,
    tags: Option<Vec<String>>,
    tags_ignore: Option<Vec<String>>,
}

impl Trigger {
    fn bare(event: &str) -> Trigger {
        Trigger {
            event: event.to_string(),
            ..Trigger::default()
        }
    }

    /// The triggers `on:` names: one, a list, or a mapping with filters.
    pub(super) fn read(on: &Value) -> Result<Vec<Trigger>, String> {
        Ok(match on {
            Value::String(event) => vec![Self::bare(event)],
            Value::Array(items) => items
                .iter()
                .map(|event| Self::bare(&Loose::to_text(event)))
                .collect(),
            Value::Object(events) => events
                .iter()
                .map(|(event, filters)| Trigger {
                    event: event.clone(),
                    branches: Texts::of(filters.get("branches")),
                    branches_ignore: Texts::of(filters.get("branches-ignore")),
                    tags: Texts::of(filters.get("tags")),
                    tags_ignore: Texts::of(filters.get("tags-ignore")),
                })
                .collect(),
            _ => return Err("`on:` names the events that start the workflow".into()),
        })
    }

    /// Whether `event` is the one it waits for.
    pub(super) fn takes(&self, event: &Event) -> bool {
        match event {
            Event::Push { r#ref, .. } => self.event == "push" && self.takes_ref(r#ref),
            Event::Dispatch { .. } => self.event == "workflow_dispatch",
        }
    }

    fn takes_ref(&self, git_ref: &str) -> bool {
        let branches = (&self.branches, &self.branches_ignore);
        let tags = (&self.tags, &self.tags_ignore);
        let (name, own, other) = if let Some(branch) = git_ref.strip_prefix("refs/heads/") {
            (branch, branches, tags)
        } else if let Some(tag) = git_ref.strip_prefix("refs/tags/") {
            (tag, tags, branches)
        } else {
            return false;
        };
        match own {
            (Some(wanted), _) => Glob::filter(wanted, name),
            (None, Some(ignored)) => !ignored.iter().any(|pattern| Glob::matches(pattern, name)),
            // Only filters for the other kind of ref: this kind never runs.
            (None, None) => other.0.is_none() && other.1.is_none(),
        }
    }
}
