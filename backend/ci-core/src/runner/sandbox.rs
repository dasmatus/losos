//! What a job's steps run in, as data: its folders seen from inside, a
//! program to run there, how one ended, and what it may use of the box.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use core::time::Duration;
use losos_states::State;

/// The job's directories as the steps see them.
#[derive(Debug, Clone)]
pub struct Inside {
    pub workspace: String,
    pub temp: String,
    pub actions: String,
    pub home: String,
}

impl Inside {
    /// Where the job's containers mount them.
    #[must_use]
    pub fn container() -> Inside {
        Inside {
            workspace: "/github/workspace".into(),
            temp: "/github/runner_temp".into(),
            actions: "/github/actions".into(),
            home: "/github/home".into(),
        }
    }
}

/// How a process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Code(i32),
    TimedOut,
    Stopped,
}

impl Exit {
    /// The step's outcome.
    #[must_use]
    pub fn outcome(self) -> State {
        match self {
            Exit::Code(0) => State::Success,
            Exit::Code(_) | Exit::TimedOut => State::Failure,
            Exit::Stopped => State::Cancelled,
        }
    }

    /// What the log says about an exit that was no success.
    #[must_use]
    pub fn complaint(self) -> Option<String> {
        match self {
            Exit::Code(0) => None,
            Exit::Code(code) => Some(format!("##[error]The step exited with {code}.")),
            Exit::TimedOut => Some("##[error]The step ran past its timeout-minutes.".to_string()),
            Exit::Stopped => Some("##[error]The job was cancelled.".to_string()),
        }
    }
}

/// A program to run in the sandbox.
pub struct Exec<'a> {
    pub argv: &'a [String],
    pub env: &'a BTreeMap<String, String>,
    pub cwd: &'a str,
    pub timeout: Duration,
}

/// What a job may use of the box that runs it.
#[derive(Debug, Clone)]
pub struct Limits {
    /// `--memory`, e.g. `2g`.
    pub memory: String,
    /// `--cpus`, e.g. `1.5`.
    pub cpus: String,
}
