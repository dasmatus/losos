//! What a pipeline said about a commit, a job at a time.

use crate::status::NewStatus;
use alloc::string::String;
use losos_states::State;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Status {
    name: String,
    #[serde(rename = "status")]
    said: String,
    description: Option<String>,
    target_url: Option<String>,
    /// A job that may fail does not fail the pipeline.
    #[serde(default)]
    allow_failure: bool,
}

impl Status {
    /// A job nobody started by hand yet did not run.
    fn state(&self) -> State {
        match self.said.as_str() {
            "success" => State::Success,
            "failed" if self.allow_failure => State::Skipped,
            "failed" => State::Failure,
            "canceled" | "canceling" => State::Cancelled,
            "skipped" | "manual" => State::Skipped,
            _ => State::Pending,
        }
    }

    #[must_use]
    pub fn kept(&self) -> NewStatus {
        NewStatus::build()
            .state(self.state())
            .context(self.name.chars().take(200).collect())
            .description(self.description.clone().unwrap_or_default())
            .target_url(self.target_url.clone().unwrap_or_default())
            .done()
    }
}

#[cfg(test)]
mod tests;
