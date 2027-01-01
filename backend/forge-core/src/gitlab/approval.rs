//! Who approved a merge request.

use super::issue::User;
use crate::github::Reviewed;
use crate::import::Moment;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Approvals {
    #[serde(default)]
    approved_by: Vec<Approval>,
}

#[derive(Debug, Clone, Deserialize)]
struct Approval {
    user: Option<User>,
    /// Older servers leave it out.
    #[serde(default, deserialize_with = "Moment::read_any")]
    approved_at: Option<String>,
}

impl Approvals {
    /// As reviews of `commit`; `otherwise` is when, if GitLab doesn't say.
    #[must_use]
    pub fn reviews(self, commit: &str, otherwise: &str) -> Vec<Reviewed> {
        let review = |one: Approval| {
            Reviewed::build()
                .id(0)
                .body(None)
                .user(User::person(one.user))
                .state("APPROVED".into())
                .submitted_at(Some(one.approved_at.unwrap_or_else(|| otherwise.into())))
                .commit_id(Some(commit.into()))
                .comments_count(0)
                .done()
        };
        self.approved_by.into_iter().map(review).collect()
    }
}

#[cfg(test)]
mod tests;
