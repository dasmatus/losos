//! What GitHub knows of a commit's checks, as the statuses of LosOS Repos.

use crate::import::Source;
use crate::status::NewStatus;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde::Deserialize;

/// A check run: a job of GitHub Actions and the like.
#[derive(Debug, Clone, Deserialize)]
pub struct Check {
    name: String,
    status: String,
    conclusion: Option<String>,
    details_url: Option<String>,
}

impl Check {
    /// A check without a conclusion is still running.
    fn state(&self) -> State {
        if self.status != "completed" {
            return State::Pending;
        }
        match self.conclusion.as_deref() {
            Some("success" | "neutral") => State::Success,
            Some("skipped") => State::Skipped,
            Some("cancelled" | "stale") => State::Cancelled,
            _ => State::Failure,
        }
    }

    #[must_use]
    pub fn status(&self) -> NewStatus {
        NewStatus::build()
            .state(self.state())
            .context(self.name.chars().take(200).collect())
            .description(String::new())
            .target_url(self.details_url.clone().unwrap_or_default())
            .done()
    }
}

/// One page of a commit's check runs.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[fields(get)]
pub struct CheckRuns {
    check_runs: Vec<Check>,
}

/// The statuses written on a commit.
#[derive(Debug, Clone, Deserialize)]
pub struct Marks {
    statuses: Vec<Mark>,
}

#[derive(Debug, Clone, Deserialize)]
struct Mark {
    context: String,
    /// Forgejo calls it `status`.
    #[serde(alias = "status")]
    state: String,
    description: Option<String>,
    target_url: Option<String>,
}

impl Marks {
    #[must_use]
    pub fn statuses(&self, source: &Source) -> Vec<NewStatus> {
        // Forgejo names its own pages without the site.
        let link = |url: &str| match url.strip_prefix('/') {
            Some(page) => format!("https://{}/{page}", source.host()),
            None => url.into(),
        };
        let kept = |mark: &Mark| {
            NewStatus::build()
                .state(State::read(&mark.state))
                .context(mark.context.chars().take(200).collect())
                .description(mark.description.clone().unwrap_or_default())
                .target_url(link(mark.target_url.as_deref().unwrap_or_default()))
                .done()
        };
        self.statuses.iter().map(kept).collect()
    }
}

#[cfg(test)]
mod tests;
