//! A merge stopped on conflicts, kept until the next snapshot records it.

use super::*;
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::merge::has_conflict_markers;
use std::fs;
use std::path::PathBuf;

/// A merge that stopped on conflicts: the other side's snapshot,
/// how to name it, and the files left with conflict markers. Kept in
/// the workspace's meta dir as `merging` until the next snapshot
/// records the merge or `merge --abort` drops it.
pub struct PendingMerge {
    pub other: ObjectId,
    pub label: String,
    pub paths: Vec<String>,
}

pub(crate) fn pending_path(repo: &Repo, workspace: &str) -> PathBuf {
    repo.meta_dir(workspace).join("merging")
}

/// The workspace's stopped merge, if any. Format: the other
/// snapshot's hex id, the label, then one marked path per line.
pub fn pending_merge(repo: &Repo, workspace: &str) -> Result<Option<PendingMerge>> {
    let text = match fs::read_to_string(pending_path(repo, workspace)) {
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

pub(crate) fn save_pending_merge(repo: &Repo, pending: &PendingMerge) -> Result<()> {
    let mut text = format!("{}\n{}\n", pending.other.to_hex(), pending.label);
    for path in &pending.paths {
        text.push_str(path);
        text.push('\n');
    }
    let path = pending_path(repo, &repo.workspace);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn clear_pending_merge(repo: &Repo) -> Result<()> {
    match fs::remove_file(pending_path(repo, &repo.workspace)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// The pending merge's files that still hold a conflict marker.
pub fn unresolved_paths(repo: &Repo, pending: &PendingMerge) -> Vec<String> {
    pending
        .paths
        .iter()
        .filter(|path| {
            fs::read(repo.root.join(path.as_str())).is_ok_and(|bytes| has_conflict_markers(&bytes))
        })
        .cloned()
        .collect()
}
