//! What starts a run: a push, or the Run button.

use alloc::string::String;

/// The events a workflow can be started by on LosOS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Push {
        r#ref: String,
        before: String,
        after: String,
        pusher: String,
    },
    /// The Run button: `workflow_dispatch`.
    Dispatch {
        r#ref: String,
        sha: String,
        actor: String,
    },
}

impl Event {
    /// `github.event_name`.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Event::Push { .. } => "push",
            Event::Dispatch { .. } => "workflow_dispatch",
        }
    }

    /// The commit the jobs check out.
    #[must_use]
    pub fn sha(&self) -> &str {
        match self {
            Event::Push { after, .. } => after,
            Event::Dispatch { sha, .. } => sha,
        }
    }

    /// `github.ref`.
    #[must_use]
    pub fn git_ref(&self) -> String {
        match self {
            Event::Push { r#ref, .. } | Event::Dispatch { r#ref, .. } => r#ref.clone(),
        }
    }

    /// Who pushed, or pressed Run.
    #[must_use]
    pub fn actor(&self) -> &str {
        match self {
            Event::Push { pusher, .. } => pusher,
            Event::Dispatch { actor, .. } => actor,
        }
    }

    /// One line for the run's list: the commit's ref.
    #[must_use]
    pub fn title(&self) -> String {
        match self {
            Event::Push { r#ref, .. } | Event::Dispatch { r#ref, .. } => {
                Self::short_ref(r#ref).into()
            }
        }
    }

    /// `refs/heads/main` → `main`.
    #[must_use]
    pub fn short_ref(git_ref: &str) -> &str {
        git_ref
            .strip_prefix("refs/heads/")
            .or_else(|| git_ref.strip_prefix("refs/tags/"))
            .unwrap_or(git_ref)
    }
}
