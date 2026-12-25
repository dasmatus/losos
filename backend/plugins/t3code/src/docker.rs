//! What the runner asks of Docker, apart from the socket.

use crate::{Frames, Number};
use alloc::string::String;
use alloc::vec::Vec;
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

/// Where a copy's container is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Life {
    /// Made or on its way out, so nothing to read yet.
    Between,
    Running,
    Ended,
}

/// A copy's container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Container {
    number: Number,
    life: Life,
}

impl Container {
    #[must_use]
    pub fn new(number: Number, life: Life) -> Self {
        Self { number, life }
    }

    /// One entry of `GET /containers/json`, if it is a copy's.
    #[must_use]
    pub fn parse(seen: &Value) -> Option<Self> {
        let number = Number::labelled(seen)?;
        let own = seen["Names"].as_array()?.iter().any(|name| {
            let name = name.as_str().and_then(|name| name.strip_prefix('/'));
            name == Some(number.name().as_str())
        });
        let life = match seen["State"].as_str()? {
            "running" | "paused" => Life::Running,
            "exited" | "dead" => Life::Ended,
            _ => Life::Between,
        };
        own.then_some(Self::new(number, life))
    }

    #[must_use]
    pub fn number(self) -> Number {
        self.number
    }

    #[must_use]
    pub fn life(self) -> Life {
        self.life
    }
}

/// The mesh's Docker, or a stand-in for it in the tests.
pub trait Docker {
    /// The copies' containers, ended ones too.
    ///
    /// # Errors
    /// Docker does not answer.
    fn containers(&self) -> Result<Vec<Container>, Fault>;

    /// The copies' disks.
    ///
    /// # Errors
    /// Docker does not answer.
    fn volumes(&self) -> Result<Vec<Number>, Fault>;

    /// What a copy's container wrote.
    ///
    /// # Errors
    /// It is gone, or Docker does not answer.
    fn log(&self, number: Number, tail: Tail) -> Result<Frames, Fault>;

    /// Delete a copy's container, unless it runs.
    ///
    /// # Errors
    /// It runs, is gone, or Docker does not answer.
    fn remove_container(&self, number: Number) -> Result<(), Fault>;

    /// Delete a copy's disk.
    ///
    /// # Errors
    /// A container uses it, it is gone, or Docker does not answer.
    fn remove_volume(&self, number: Number) -> Result<(), Fault>;
}

#[cfg(test)]
#[path = "docker_tests.rs"]
mod tests;
