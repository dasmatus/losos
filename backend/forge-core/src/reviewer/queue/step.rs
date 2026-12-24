//! How far a review is, in the words of the head commit's status, and how
//! long the worker rests.

use alloc::format;
use alloc::string::{String, ToString};
use core::time::Duration;
use losos_states::State;

/// A step of one review, as the Checks box shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Put back: the box's code model is still being downloaded.
    NoModel,
    Reading,
    /// This many files done of so many.
    Reviewing {
        done: usize,
        total: usize,
    },
    /// Posted with this many comments.
    Posted(usize),
    /// Put back: the box was short of memory.
    NoMemory,
    Failed,
}

impl Step {
    /// What a review that stopped with `error` comes to: Ollama says so when
    /// the model does not fit, and that passes.
    #[must_use]
    pub fn after(error: &str) -> Step {
        if error.contains("memory") {
            Step::NoMemory
        } else {
            Step::Failed
        }
    }

    /// The commit status's state.
    #[must_use]
    pub fn state(self) -> State {
        match self {
            Step::NoModel | Step::Reading | Step::NoMemory => State::Pending,
            Step::Reviewing { .. } => State::Running,
            Step::Posted(_) => State::Success,
            Step::Failed => State::Error,
        }
    }

    /// The commit status's description.
    #[must_use]
    pub fn description(self) -> String {
        match self {
            Step::NoModel => "Waiting for the box's code model to download".to_string(),
            Step::Reading => "Reading the changes".to_string(),
            Step::Reviewing { done, total } => format!(
                "Reviewing: {done} of {total} {} done",
                if total == 1 { "file" } else { "files" }
            ),
            Step::Posted(0) => "Found nothing to comment on".to_string(),
            Step::Posted(1) => "Left 1 comment".to_string(),
            Step::Posted(many) => format!("Left {many} comments"),
            Step::NoMemory => "Waiting for memory: the box is busy".to_string(),
            Step::Failed => "Could not finish the review".to_string(),
        }
    }
}

/// How long the worker waits for the bell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rest {
    /// Before asking again when the model is still being downloaded or the
    /// box was short of memory.
    Retry,
    /// While the queue is empty or could not be read.
    Idle,
}

impl Rest {
    #[must_use]
    pub fn duration(self) -> Duration {
        match self {
            Rest::Retry => Duration::from_secs(300),
            Rest::Idle => Duration::from_secs(60),
        }
    }
}
