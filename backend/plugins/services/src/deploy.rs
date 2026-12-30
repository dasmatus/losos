//! How the last start of something went, as the job that starts it wrote.

use alloc::string::{String, ToString};
use losos_states::State;
use serde_json::Value;

/// One start: `{"phase": …, "message": …}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(message), copy(phase))]
pub struct Deploy {
    phase: Phase,
    message: Option<String>,
}

/// Where that start is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    /// Nothing was written yet.
    #[default]
    Asked,
    Installing,
    Running,
    Failed,
    Removing,
}

impl Deploy {
    /// Read from a deploy's file or an app's record.
    #[must_use]
    pub fn parse(doc: &Value) -> Self {
        let phase = match doc["phase"].as_str() {
            Some("installing") => Phase::Installing,
            Some("running") => Phase::Running,
            Some("failed") => Phase::Failed,
            Some("removing") => Phase::Removing,
            _ => Phase::Asked,
        };
        Self {
            phase,
            message: doc["message"]
                .as_str()
                .filter(|said| !said.is_empty())
                .map(ToString::to_string),
        }
    }

    /// The state of something that has no stack on its account's Docker.
    #[must_use]
    pub fn without_stack(&self) -> State {
        match self.phase {
            Phase::Asked => State::Starting,
            Phase::Installing => State::Preparing,
            Phase::Running => State::Stopped,
            Phase::Failed => State::Failed,
            Phase::Removing => State::Removing,
        }
    }

    /// Whether what runs is the version before this start.
    #[must_use]
    pub fn went_back(&self) -> bool {
        self.phase == Phase::Failed
    }

    /// Whether it is on its way off the box, whatever still runs of it.
    #[must_use]
    pub fn is_leaving(&self) -> bool {
        self.phase == Phase::Removing
    }
}
