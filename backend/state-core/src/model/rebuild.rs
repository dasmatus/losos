//! The last or current rebuild of the box.

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// Lifecycle of the last or current `nixos-rebuild`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RebuildState {
    /// None has run yet.
    Idle,
    /// Its unit is running.
    Building,
    /// It finished.
    Done,
    /// It did not; [`Rebuild::message`] says why.
    Failed,
}

impl RebuildState {
    /// The wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            RebuildState::Idle => "idle",
            RebuildState::Building => "building",
            RebuildState::Done => "done",
            RebuildState::Failed => "failed",
        }
    }
}

/// One tracked rebuild. Persisted inside [`State`](super::State); never returned on its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rebuild {
    /// Its id, unique on the box.
    pub job: String,
    /// Where it is.
    pub state: RebuildState,
    /// Absent in an older state file; decodes as 0.
    #[serde(default)]
    pub progress: i64,
    /// Absent in an older state file; decodes as "".
    #[serde(default)]
    pub message: String,
}
