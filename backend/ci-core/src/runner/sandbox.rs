//! What a job's steps run in, as data: its folders seen from inside, a
//! program to run there, how one ended, and what it may use of the box.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use core::time::Duration;
use losos_states::State;

/// The job's directories as the steps see them.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, build)]
pub struct Inside {
    workspace: String,
    temp: String,
    actions: String,
    home: String,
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
    /// Why a step that still runs has to end now, if it does.
    #[must_use]
    pub fn early(stopped: bool, expired: bool) -> Option<Exit> {
        if stopped {
            Some(Exit::Stopped)
        } else {
            expired.then_some(Exit::TimedOut)
        }
    }

    /// The code the agent wrote beside a step; -1 when it is no number.
    #[must_use]
    pub fn written(code: &str) -> Exit {
        Exit::Code(code.trim().parse().unwrap_or(-1))
    }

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
#[derive(losos_fields::Fields)]
#[fields(get(argv, env, cwd), copy(timeout), build)]
pub struct Exec<'a> {
    argv: &'a [String],
    env: &'a BTreeMap<String, String>,
    cwd: &'a str,
    timeout: Duration,
}

/// What a job may use of the box that runs it.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, new)]
pub struct Limits {
    /// `--memory`, e.g. `2g`.
    memory: String,
    /// `--cpus`, e.g. `1.5`.
    cpus: String,
}

#[cfg(test)]
mod tests;
