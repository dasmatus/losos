//! What a job's Swarm tasks say about it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Where a job is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// No box has taken it yet, or its image is still being fetched.
    Queued,
    Running,
    /// Ended with exit code 0.
    Done,
    /// Ended with another exit code, or never started.
    Failed,
    /// The Swarm stopped it: its box closed its window or went away.
    Interrupted,
}

impl State {
    /// Whether nothing more will happen to the job.
    #[must_use]
    pub fn ended(self) -> bool {
        !matches!(self, Self::Queued | Self::Running)
    }

    /// The state of one task by Swarm's word for it.
    fn of(word: &str) -> Self {
        match word {
            "running" => Self::Running,
            "complete" => Self::Done,
            "failed" | "rejected" => Self::Failed,
            "shutdown" | "orphaned" | "remove" => Self::Interrupted,
            _ => Self::Queued,
        }
    }
}

/// One look at a job on the Swarm.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(exit_code, why), copy(state), edit(state), build)]
pub struct Seen {
    state: State,
    /// The container's exit code, once it has one.
    exit_code: Option<i64>,
    /// Why a job waits or did not start, in Docker's words.
    why: Option<String>,
}

impl Seen {
    /// Read `GET /tasks` for one job's service. A job the Swarm stopped is
    /// queued again as a second task, so an interrupted one is found among
    /// all of them, not in the newest alone.
    #[must_use]
    pub fn read(tasks: &Value) -> Self {
        let all: Vec<Self> = tasks
            .as_array()
            .into_iter()
            .flatten()
            .map(Self::task)
            .collect();
        for state in [
            State::Done,
            State::Failed,
            State::Interrupted,
            State::Running,
        ] {
            if let Some(seen) = all.iter().find(|seen| seen.state == state) {
                return seen.clone();
            }
        }
        all.into_iter().next().unwrap_or(Self {
            state: State::Queued,
            exit_code: None,
            why: None,
        })
    }

    /// A job whose service is no longer on the Swarm.
    #[must_use]
    pub fn lost() -> Self {
        Self {
            state: State::Interrupted,
            exit_code: None,
            why: Some("its service is gone from the Swarm".to_string()),
        }
    }

    /// Whether Swarm is taking the task off its box: it wants a running one
    /// gone, or the box's labels stopped matching, as when the window closes.
    fn taken_off(task: &Value) -> bool {
        let word = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let status = &task["Status"];
        let unwanted = matches!(word(&task["DesiredState"]).as_str(), "shutdown" | "remove");
        match word(&status["State"]).as_str() {
            "running" => unwanted,
            "rejected" => word(&status["Err"]).contains("no longer meets constraints"),
            _ => false,
        }
    }

    fn task(task: &Value) -> Self {
        let status = &task["Status"];
        let word = status["State"].as_str().unwrap_or_default();
        let mut state = State::of(word);
        if Self::taken_off(task) {
            state = State::Interrupted;
        }
        let exit_code = status["ContainerStatus"]["ExitCode"]
            .as_i64()
            .filter(|_| matches!(word, "complete" | "failed"));
        Self {
            state,
            exit_code,
            why: status["Err"].as_str().map(str::to_string),
        }
    }
}
