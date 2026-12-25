//! What the runner asks of Docker, apart from the socket.

use crate::Frames;
use alloc::string::String;
use serde_json::Value;

/// Why Docker did not do it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// It is not there.
    Missing,
    /// A container runs or still holds the disk.
    Busy,
    /// Docker does not answer, or not with what was asked.
    Silent(String),
}

/// How much of a log to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    /// The end, enough on almost every read.
    End,
    /// All that Docker keeps, two files of 1 MB.
    Whole,
}

/// Where the machine's container is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Life {
    /// Made or on its way out, so nothing to read yet.
    Between,
    Running,
    Ended,
}

impl Life {
    /// `State` in `GET /containers/t3code/json`.
    #[must_use]
    pub fn parse(seen: &Value) -> Option<Self> {
        Some(match seen["State"]["Status"].as_str()? {
            "running" | "paused" => Self::Running,
            "exited" | "dead" => Self::Ended,
            _ => Self::Between,
        })
    }
}

/// The mesh's Docker, or a stand-in for it in the tests. Everything here is
/// about the one container and the one volume named `t3code`.
pub trait Docker {
    /// Where the machine's container is.
    ///
    /// # Errors
    /// There is none, or Docker does not answer.
    fn life(&self) -> Result<Life, Fault>;

    /// Whether the box has the machine's disk.
    ///
    /// # Errors
    /// Docker does not answer.
    fn has_disk(&self) -> Result<bool, Fault>;

    /// What the machine's container wrote.
    ///
    /// # Errors
    /// It is gone, or Docker does not answer.
    fn log(&self, tail: Tail) -> Result<Frames, Fault>;

    /// Delete the container, unless it runs.
    ///
    /// # Errors
    /// It runs, is gone, or Docker does not answer.
    fn remove_container(&self) -> Result<(), Fault>;

    /// Delete the disk.
    ///
    /// # Errors
    /// A container uses it, it is gone, or Docker does not answer.
    fn remove_disk(&self) -> Result<(), Fault>;
}

#[cfg(test)]
#[path = "docker_tests.rs"]
mod tests;
