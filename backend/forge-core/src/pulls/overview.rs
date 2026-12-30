//! What a list of pull requests tells about each one beside its text.

use super::{CheckTally, StackPlace};
use serde::Serialize;
use serde_json::{json, Value};

/// Where the review of a pull request stands, over all its reviewers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStanding {
    ChangesRequested,
    Approved,
    /// Someone was asked and nobody has decided yet.
    Requested,
}

/// What is not known is `None`, and the pages leave it out.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct PullOverview {
    checks: Option<CheckTally>,
    comments: i64,
    review: Option<ReviewStanding>,
    linked_issues: Option<i64>,
    stack: Option<StackPlace>,
}

impl PullOverview {
    #[must_use]
    pub fn json(self) -> Value {
        let checks = self.checks.map(|tally| {
            let mut doc = json!(tally);
            doc["state"] = json!(tally.state());
            doc
        });
        json!({
            "checks": checks,
            "comments": self.comments,
            "review": self.review,
            "linked_issues": self.linked_issues,
            "stack": self.stack,
        })
    }
}
