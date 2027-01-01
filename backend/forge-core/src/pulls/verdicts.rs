//! Who has reviewed a pull request, and who was asked to.

use super::ReviewStanding;
use crate::records::{Review, ReviewState, User};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// One reviewer's latest verdict that counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    login: String,
    state: ReviewState,
    commit_id: String,
}

/// Each reviewer's latest verdict, in the order they first answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdicts(Vec<Verdict>);

impl Verdicts {
    /// Out of all reviews, oldest first. A comment changes no verdict.
    #[must_use]
    pub fn latest(reviews: &[Review]) -> Verdicts {
        let mut latest: Vec<Verdict> = Vec::new();
        for review in reviews {
            let new = Verdict {
                login: review.reviewer().clone(),
                state: review.state(),
                commit_id: review.commit_id().clone(),
            };
            match latest.iter_mut().find(|had| had.login == new.login) {
                Some(_) if new.state == ReviewState::Commented => {}
                Some(had) => *had = new,
                None => latest.push(new),
            }
        }
        Verdicts(latest)
    }

    /// What they add up to: one person asking for changes outweighs any
    /// approval. The verdict of someone in `requested`, asked again, waits.
    #[must_use]
    pub fn standing(&self, requested: &[String]) -> Option<ReviewStanding> {
        let says = |state: ReviewState| {
            self.0
                .iter()
                .any(|verdict| verdict.state == state && !requested.contains(&verdict.login))
        };
        if says(ReviewState::ChangesRequested) {
            Some(ReviewStanding::ChangesRequested)
        } else if says(ReviewState::Approved) {
            Some(ReviewStanding::Approved)
        } else {
            (!requested.is_empty()).then_some(ReviewStanding::Requested)
        }
    }

    /// Whether someone's latest verdict asks for changes, even when they were
    /// asked to look again since.
    #[must_use]
    pub fn want_changes(&self) -> bool {
        let wants = |verdict: &Verdict| verdict.state == ReviewState::ChangesRequested;
        self.0.iter().any(wants)
    }

    /// The reviewers as the pages list them: those who answered, then those
    /// `requested` who have not. `is_bot` says whether a login is a program.
    ///
    /// # Errors
    /// What `is_bot` fails with.
    pub fn json<Failure>(
        &self,
        requested: &[User],
        mut is_bot: impl FnMut(&str) -> Result<bool, Failure>,
    ) -> Result<Value, Failure> {
        let mut list = Vec::new();
        for verdict in &self.0 {
            if requested.iter().any(|user| *user.login() == verdict.login) {
                continue;
            }
            list.push(json!({
                "login": verdict.login,
                "is_bot": is_bot(&verdict.login)?,
                "state": verdict.state,
                "commit_id": verdict.commit_id,
                "requested": false,
            }));
        }
        for user in requested {
            let before = self.0.iter().find(|verdict| verdict.login == *user.login());
            list.push(json!({
                "login": user.login(),
                "is_bot": user.is_bot(),
                "state": "requested",
                "previous": before.map(|verdict| verdict.state),
                "requested": true,
            }));
        }
        Ok(Value::Array(list))
    }
}
