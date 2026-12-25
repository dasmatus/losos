//! A merge stopped on conflicts, kept until the next snapshot records it.

use super::{Repo, TextMerge};
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use std::fs;
use std::path::PathBuf;

/// A merge that stopped on conflicts: the other side's snapshot,
/// how to name it, and the files left with conflict markers. Kept in
/// the workspace's meta dir as `merging` until the next snapshot
/// records the merge or `merge --abort` drops it.
#[derive(losos_fields::Fields)]
#[fields(get(label, paths), copy(other), build)]
pub(crate) struct PendingMerge {
    other: ObjectId,
    label: String,
    paths: Vec<String>,
}

impl Repo {
    pub(crate) fn pending_path(&self, workspace: &str) -> PathBuf {
        self.meta_dir(workspace).join("merging")
    }

    /// The workspace's stopped merge, if any. Format: the other
    /// snapshot's hex id, the label, then one marked path per line.
    pub(crate) fn pending_merge(&self, workspace: &str) -> Result<Option<PendingMerge>> {
        let text = match fs::read_to_string(self.pending_path(workspace)) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let mut lines = text.lines();
        let other = ObjectId::from_hex(lines.next().unwrap_or("").trim()).map_err(Fail::from)?;
        let label = lines.next().unwrap_or("").to_string();
        let paths = lines
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        Ok(Some(PendingMerge {
            other,
            label,
            paths,
        }))
    }

    pub(crate) fn save_pending_merge(&self, pending: &PendingMerge) -> Result<()> {
        let mut text = format!("{}\n{}\n", pending.other.to_hex(), pending.label);
        for path in &pending.paths {
            text.push_str(path);
            text.push('\n');
        }
        let path = self.pending_path(self.workspace());
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    pub(crate) fn clear_pending_merge(&self) -> Result<()> {
        match fs::remove_file(self.pending_path(self.workspace())) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    /// The pending merge's files that still hold a conflict marker.
    pub(crate) fn unresolved_paths(&self, pending: &PendingMerge) -> Vec<String> {
        pending
            .paths
            .iter()
            .filter(|path| {
                fs::read(self.root().join(path.as_str()))
                    .is_ok_and(|bytes| bytes.has_conflict_markers())
            })
            .cloned()
            .collect()
    }
}
