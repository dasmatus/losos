//! Commit statuses: what a check said about a commit, the shape GitHub and
//! Gitea use. One per repository, commit and context: a new state for the
//! same context replaces the old one.

use alloc::string::String;
use losos_states::State;
use serde::{Deserialize, Serialize};

/// A status as it is written.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get, set(state, target_url), edit(state), build)]
#[serde(rename_all = "camelCase")]
pub struct NewStatus {
    state: State,
    #[serde(default)]
    context: String,
    #[serde(default)]
    description: String,
    #[serde(default, alias = "target_url")]
    target_url: String,
}

impl NewStatus {
    /// The states a status may be in. `running`, `cancelled` and `skipped` are LosOS's
    /// own; `warning` is Gitea's.
    #[must_use]
    pub fn states() -> [State; 8] {
        [
            State::Pending,
            State::Running,
            State::Success,
            State::Failure,
            State::Error,
            State::Cancelled,
            State::Skipped,
            State::Warning,
        ]
    }

    /// Why this status is refused, or `None`.
    #[must_use]
    pub fn fault(&self) -> Option<&'static str> {
        if !Self::states().contains(&self.state) {
            Some("The state is pending, running, success, failure, error, cancelled, skipped or warning.")
        } else if self.context.len() > 255 || self.context.contains('\n') {
            Some("The context is one line of at most 255 characters.")
        } else if self.description.len() > 1000 {
            Some("The description is at most 1000 characters.")
        } else if self.target_url.len() > 2000
            || !(self.target_url.is_empty()
                || self.target_url.starts_with('/')
                || self.target_url.starts_with("https://")
                || self.target_url.starts_with("http://"))
        {
            Some("The target URL is a path on this box or an http(s) address.")
        } else {
            None
        }
    }

    /// The context it is kept under: `default` when it names none.
    #[must_use]
    pub fn kept_context(&self) -> &str {
        match self.context.trim() {
            "" => "default",
            context => context,
        }
    }
}

/// A status as it is read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(state), edit(state), build)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    context: String,
    state: State,
    description: String,
    target_url: String,
    creator: String,
    created: String,
    updated: String,
}

impl Status {
    /// One state for many: failure if any failed, pending while any runs,
    /// success when all passed, `none` with nothing to say.
    #[must_use]
    pub fn combined(statuses: &[Status]) -> &'static str {
        let any = |states: &[State]| statuses.iter().any(|status| states.contains(&status.state));
        if statuses.is_empty() {
            "none"
        } else if any(&[State::Failure, State::Error, State::Cancelled]) {
            "failure"
        } else if any(&[State::Pending, State::Running]) {
            "pending"
        } else {
            "success"
        }
    }
}

#[cfg(test)]
mod tests;
