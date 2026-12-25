//! Backups and restores as jobs, and the password of a bought backup door.

use alloc::format;
use alloc::string::String;
use serde::{Deserialize, Serialize};

mod door;
pub use door::Door;

/// Which script a job runs. The spelling is the one losos-project/common's
/// `losos-backup` uses, in `state.json` and in the unit's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The backup script.
    Backup,
    /// The restore script.
    Restore,
}

impl Kind {
    /// `backup` or `restore`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Backup => "backup",
            Kind::Restore => "restore",
        }
    }
}

/// Where a job is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    /// Its unit is running, or about to.
    Running,
    /// It finished.
    Done,
    /// It did not; [`Job::message`] says why.
    Failed,
    /// The owner stopped it.
    Cancelled,
}

/// The last or current backup or restore. Persisted in `state.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(id, state, message, unknown_polls),
    copy(kind),
    set(state, finished_at, message, unknown_polls),
    edit(state, unknown_polls),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    /// Which of the two it is.
    kind: Kind,
    /// Its id, unique on the box.
    #[serde(rename = "job")]
    id: String,
    /// Where it is.
    state: JobState,
    /// Unix seconds.
    started_at: u64,
    /// Unix seconds, once it ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    finished_at: Option<u64>,
    /// The last line of the script's log on a failure, for the owner.
    #[serde(default)]
    message: String,
    /// Polls in a row that could not read the unit: the rebuild watcher's
    /// grace, counted here so a restart of lososd does not reset it.
    #[serde(default, skip_serializing_if = "Job::is_zero")]
    unknown_polls: u32,
}

impl Job {
    fn is_zero<T: Default + PartialEq>(count: &T) -> bool {
        *count == T::default()
    }

    /// Whether it has not ended yet.
    #[must_use]
    pub fn running(&self) -> bool {
        self.state == JobState::Running
    }

    /// The transient unit a job runs as, `losos-backup-<job>` or
    /// `losos-restore-<job>`: one per job, so a poll never reads an earlier
    /// run's outcome.
    #[must_use]
    pub fn unit(kind: Kind, job: &str) -> String {
        format!("losos-{}-{job}", kind.as_str())
    }
}

/// Something that cannot happen now: a job already running, an erase under
/// way. Answered as a 409 with the sentence.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), new)]
#[error("{0}")]
pub struct Busy(&'static str);

#[cfg(test)]
mod tests;
