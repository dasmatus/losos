//! Commit statuses: what a check said about a commit, the shape GitHub and
//! Gitea use. One per repository, commit and context: a new state for the
//! same context replaces the old one.

use alloc::string::String;
use losos_states::State;
use serde::{Deserialize, Serialize};

/// A status as it is written.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewStatus {
    pub state: State,
    #[serde(default)]
    pub context: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, alias = "target_url")]
    pub target_url: String,
}

impl NewStatus {
    /// The states a status may be in. `running` and `cancelled` are LosOS's
    /// own; `warning` is Gitea's.
    #[must_use]
    pub fn states() -> [State; 7] {
        [
            State::Pending,
            State::Running,
            State::Success,
            State::Failure,
            State::Error,
            State::Cancelled,
            State::Warning,
        ]
    }

    /// Why this status is refused, or `None`.
    #[must_use]
    pub fn fault(&self) -> Option<&'static str> {
        if !Self::states().contains(&self.state) {
            Some("The state is pending, running, success, failure, error, cancelled or warning.")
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub context: String,
    pub state: State,
    pub description: String,
    pub target_url: String,
    pub creator: String,
    pub created: String,
    pub updated: String,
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
mod tests {
    use super::*;

    fn st(state: &str) -> Status {
        Status {
            context: "c".into(),
            state: State::read(state),
            description: String::new(),
            target_url: String::new(),
            creator: String::new(),
            created: String::new(),
            updated: String::new(),
        }
    }

    #[test]
    fn combined_states() {
        assert_eq!(Status::combined(&[]), "none");
        assert_eq!(Status::combined(&[st("success"), st("running")]), "pending");
        assert_eq!(Status::combined(&[st("pending"), st("failure")]), "failure");
        assert_eq!(Status::combined(&[st("success"), st("warning")]), "success");
    }

    #[test]
    fn odd_statuses_are_refused() {
        let s = |state: &str, url: &str| NewStatus {
            state: State::read(state),
            context: "x".into(),
            description: String::new(),
            target_url: url.into(),
        };
        assert!(s("done", "").fault().is_some());
        assert!(s("success", "javascript:alert(1)").fault().is_some());
        assert!(s("success", "https://example.org/x").fault().is_none());
    }

    #[test]
    fn a_status_without_a_context_is_the_default_one() {
        let read = |text: &str| serde_json::from_str::<NewStatus>(text).unwrap();
        let bare = read(r#"{"state":"success","target_url":"/ci/runs/1"}"#);
        assert_eq!(bare.kept_context(), "default");
        assert_eq!(bare.target_url, "/ci/runs/1");
        let named = read(r#"{"state":"success","context":" CI / build "}"#);
        assert_eq!(named.kept_context(), "CI / build");
    }
}
