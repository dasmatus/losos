//! What a service's settings were before a change, kept until it is known
//! whether the change helped. A box that loses power in between still goes
//! back.

use std::path::PathBuf;

use losos_repair_core::Kind;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The settings before the change: an app's `{title, compose, files}`, or a
/// Store service's values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(id, before, project), new)]
pub(super) struct Undo {
    kind: String,
    id: String,
    before: Value,
    /// A Store service that ran from a project's file for the try: which
    /// one, so that a person's own is never taken away.
    #[serde(default)]
    project: Option<String>,
}

impl Undo {
    pub(super) fn kind(&self) -> Option<Kind> {
        Kind::named(&self.kind)
    }
}

/// The file it is in.
pub(super) struct UndoFile(PathBuf);

impl UndoFile {
    pub(super) fn at(path: PathBuf) -> Self {
        Self(path)
    }

    pub(super) fn read(&self) -> Option<Undo> {
        serde_json::from_slice(&std::fs::read(&self.0).ok()?).ok()
    }

    pub(super) fn write(&self, undo: &Undo) -> anyhow::Result<()> {
        crate::io_backend::atomic_write_secret(&self.0, &serde_json::to_vec(undo)?)
    }

    pub(super) fn remove(&self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
