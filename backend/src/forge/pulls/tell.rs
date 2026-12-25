//! Telling whoever listens (the CI, the code reviewer, `events`) what
//! happened to a pull request.

use super::Pulls;
use crate::forge::db::{Issue, User};
use crate::forge::events;
use losos_forge_core::git::Ref;

impl Pulls<'_> {
    /// The commit its head is at, on record or in the branch.
    fn head(&self, pull: &Issue) -> Option<String> {
        pull.head_sha().clone().or_else(|| {
            let branch = pull.head_branch().as_deref()?;
            self.commit(branch).ok().flatten()
        })
    }

    /// That it was opened, synchronised, reviewed, closed, reopened or
    /// merged, and who did it (`actor`; empty when a push did).
    pub(super) fn notify(&self, action: &str, pull: &Issue, actor: &str) {
        let full = |branch: &Option<String>| Ref::head(branch.as_deref().unwrap_or_default());
        events::pull_request(
            action,
            self.repo(),
            events::PullRequest::build()
                .number(pull.number())
                .title(pull.title().clone())
                .head_ref(full(pull.head_branch()))
                .head_sha(self.head(pull).unwrap_or_default())
                .base_ref(full(pull.base_branch()))
                .author(pull.poster().clone())
                .actor(actor.to_string())
                .done(),
        );
    }

    /// Someone was asked to review: the code reviewer starts on it when it
    /// is the one asked.
    pub(super) fn review_requested(&self, pull: &Issue, who: &User) {
        tracing::info!(
            repo = format!("{}/{}", self.repo().owner(), self.repo().name()),
            number = pull.number(),
            reviewer = who.login().as_str(),
            "review requested"
        );
        if let Some(head) = self.head(pull) {
            crate::forge::reviewer::worker::Asked::review_requested(
                self.state(),
                self.repo().id(),
                pull.id(),
                &head,
                who.id(),
            );
        }
    }
}
