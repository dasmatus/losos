//! How syncing is doing, kept in a file beside its record, for `losos sync
//! status` and the `LosOS` app.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::base::Base;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    /// Nothing ran yet.
    #[default]
    Off,
    Syncing,
    Synced,
    /// The person paused it, on this device alone.
    Paused,
    /// The last pass stopped, and why is in `detail`.
    Failed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(done, detail, skipped), copy(stage), with)]
#[serde(rename_all = "camelCase", default)]
pub struct Status {
    stage: Stage,
    folder: String,
    /// Changes done of those the pass found.
    done: usize,
    total: usize,
    /// What stopped it.
    detail: Option<String>,
    /// Files left as they are, and why.
    skipped: Vec<String>,
}

impl Status {
    /// The status in `state`, a folder of [`super::Folder::state`].
    #[must_use]
    pub fn load(state: &Path) -> Status {
        std::fs::read(state.join("status.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// # Errors
    /// When the file cannot be written.
    pub fn save(&self, state: &Path) -> io::Result<()> {
        Base::put(&state.join("status.json"), &serde_json::to_vec(self)?)
    }

    /// The one line people read: `Synced`, `Syncing 3 of 12`.
    #[must_use]
    pub fn line(&self) -> String {
        match self.stage {
            Stage::Off => crate::tr!("tui.sync.off"),
            Stage::Syncing if self.total == 0 => crate::tr!("tui.sync.looking"),
            Stage::Syncing => crate::tr!("tui.sync.working", done = self.done, total = self.total),
            Stage::Synced if self.skipped.is_empty() => crate::tr!("tui.sync.synced"),
            Stage::Synced => crate::tr!("tui.sync.skipped", count = self.skipped.len()),
            Stage::Paused => crate::tr!("tui.sync.paused"),
            Stage::Failed => crate::tr!("tui.sync.failed"),
        }
    }
}
