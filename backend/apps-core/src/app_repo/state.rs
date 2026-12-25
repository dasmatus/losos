//! How an app's repository stands with LosOS Repos.

use alloc::{
    format,
    string::{String, ToString},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Kept with the app, and shown on its page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoState {
    /// `owner/name` on LosOS Repos, once lososd has picked the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `synced`, `local` (LosOS Repos is off or not reached yet), `diverged`
    /// (both sides moved; nothing is touched) or `refused` (a push the checks
    /// turned down).
    pub state: String,
    /// The sentence the app's page shows for anything but `synced`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
}

impl RepoState {
    #[must_use]
    pub fn new(name: Option<String>, state: &str, detail: impl Into<String>) -> Self {
        Self {
            name,
            state: state.to_string(),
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
