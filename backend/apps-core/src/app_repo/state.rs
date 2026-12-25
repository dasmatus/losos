//! How an app's repository stands with LosOS Repos.

use alloc::{format, string::String};
use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Kept with the app, and shown on its page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(name, state), edit(state))]
pub struct RepoState {
    /// `owner/name` on LosOS Repos, once lososd has picked the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// `synced`, `local` (LosOS Repos is off or not reached yet), `diverged`
    /// (both sides moved) or `refused` (the checks turned a push down).
    state: State,
    /// The sentence the app's page shows for anything but `synced`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    detail: String,
}

impl RepoState {
    #[must_use]
    pub fn new(name: Option<String>, state: State, detail: impl Into<String>) -> Self {
        Self {
            name,
            state,
            detail: detail.into(),
        }
    }

    /// The repository's page on the box, relative to the front vhost.
    fn page_url(&self) -> Option<String> {
        self.name.as_ref().map(|name| format!("/repos/{name}"))
    }

    /// What the app's JSON carries for the page.
    #[must_use]
    pub fn view(&self) -> Value {
        json!({
            "name": self.name,
            "url": self.page_url(),
            "state": self.state,
            "detail": self.detail,
        })
    }
}
