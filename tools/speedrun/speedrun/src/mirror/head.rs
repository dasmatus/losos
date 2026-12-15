//! HEAD as the store keeps it, in `git-head`.

use std::fs;
use std::path::Path;

use speedrun_core::hash::ObjectId;

use crate::error::Result;

use super::atomic::WriteAtomically;

/// A branch (`refs/heads/x`) or a detached speedrun id.
pub(super) enum Head {
    Branch(String),
    Detached(ObjectId),
}

impl Head {
    pub(super) fn read(common: &Path) -> Option<Head> {
        let text = fs::read_to_string(common.join("git-head")).ok()?;
        let text = text.trim();
        if let Some(name) = text.strip_prefix("ref: ") {
            return Some(Head::Branch(name.to_string()));
        }
        ObjectId::from_hex(text).ok().map(Head::Detached)
    }

    pub(super) fn write(&self, common: &Path) -> Result<()> {
        let text = match self {
            Head::Branch(name) => format!("ref: {name}\n"),
            Head::Detached(id) => format!("{}\n", id.to_hex()),
        };
        common.join("git-head").write_atomically(text.as_bytes())
    }

    /// HEAD's branch without `refs/heads/`, if it names one.
    pub(super) fn branch(common: &Path) -> Option<String> {
        match Head::read(common)? {
            Head::Branch(name) => name.strip_prefix("refs/heads/").map(str::to_string),
            Head::Detached(_) => None,
        }
    }
}
