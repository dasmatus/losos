//! What running a job asks of the Swarm.

use losos_jobs::{Logs, Record, Seen};
use serde::Serialize;

/// One box of the Swarm that can take a job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobBox {
    /// The engine's `losos.node` label, which places the job.
    pub node: String,
    pub name: String,
    pub ready: bool,
    pub vcpus: u64,
    pub memory_mib: u64,
}

/// A Swarm manager that runs jobs. [`crate::docker::Daemon`] is the real one.
pub trait JobEngine {
    /// The boxes of the Swarm, or `None` when this box does not manage one:
    /// it is in none, or in an edge's as a worker.
    ///
    /// # Errors
    /// The engine does not answer.
    fn boxes(&self) -> anyhow::Result<Option<Vec<JobBox>>>;

    /// Start the service of `job`.
    ///
    /// # Errors
    /// The engine refuses.
    fn start(&self, job: &Record) -> anyhow::Result<()>;

    /// The names of the job services there are.
    ///
    /// # Errors
    /// The engine does not answer.
    fn names(&self) -> anyhow::Result<Vec<String>>;

    /// One look at a job's tasks.
    ///
    /// # Errors
    /// The engine does not answer.
    fn look(&self, id: &str) -> anyhow::Result<Seen>;

    /// The end of what a job wrote.
    ///
    /// # Errors
    /// The engine does not answer.
    fn logs(&self, id: &str) -> anyhow::Result<Logs>;

    /// Remove a job's service, which stops it; one that is gone is fine.
    ///
    /// # Errors
    /// The engine refuses.
    fn remove(&self, id: &str) -> anyhow::Result<()>;
}
