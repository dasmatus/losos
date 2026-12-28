//! What a report or the edge's word about a job means for its row.

use super::{EdgeJob, Report};
use alloc::string::String;
use losos_states::State;
use serde_json::{Map, Value};

impl EdgeJob {
    /// The state of the job here. A job the edge lost is an error. `None`
    /// for a word no job here has, from a newer edge.
    #[must_use]
    pub fn job_state(&self) -> Option<State> {
        match self.state {
            State::Lost => Some(State::Error),
            State::Queued
            | State::Running
            | State::Success
            | State::Failure
            | State::Error
            | State::Cancelled => Some(self.state),
            _ => None,
        }
    }

    /// Whether the edge names another runner than the row's.
    #[must_use]
    pub fn moved_from(&self, runner: &str) -> bool {
        self.runner.as_deref().is_some_and(|name| name != runner)
    }
}

impl Report {
    /// A piece of the log of a job that goes on.
    #[must_use]
    pub fn piece(log: String) -> Report {
        Report {
            log,
            ..Report::default()
        }
    }

    /// The last piece of the log, with how the job ended.
    #[must_use]
    pub fn last(log: String, state: State, outputs: &Map<String, Value>) -> Report {
        Report {
            log,
            state: Some(state),
            exit_code: Some(i64::from(state != State::Success)),
            outputs: Some(outputs.clone()),
        }
    }

    /// The state the job ended in, once this report says it did. Any other
    /// word is an error: the runner is done, whatever it calls it.
    #[must_use]
    pub fn ended(&self) -> Option<State> {
        self.state.map(|state| match state {
            State::Success | State::Failure | State::Cancelled => state,
            _ => State::Error,
        })
    }
}

#[cfg(test)]
mod tests;
