//! A merge that stopped on conflicts: markers in the files, and the report.

use super::{FlattenTree, FsStore, Objects, Repo, TextMerge};
use crate::error::{Fail, Result};
use speedrun_core::hash::ObjectId;
use speedrun_core::merge::MergeConflict;
use speedrun_core::object::Mode;
use speedrun_core::tree::FileMap;
use std::fs;

impl Repo {
    /// Writes conflict markers into each regular text file all three of
    /// `(base, ours, theirs)` hold, and returns the paths it marked.
    pub(crate) fn mark_conflicts(
        &self,
        store: &mut FsStore,
        (base_tree, ours_tree, theirs_tree): (Option<ObjectId>, ObjectId, ObjectId),
        conflicts: &[MergeConflict],
        label: &str,
    ) -> Result<Vec<String>> {
        let base_files = match base_tree {
            Some(t) => store.flatten_root(&t)?,
            None => FileMap::new(),
        };
        let ours_files = store.flatten_root(&ours_tree)?;
        let theirs_files = store.flatten_root(&theirs_tree)?;
        let regular = |m: Mode| m == Mode::File || m == Mode::Exec;
        let ours_label = format!("workspace '{}'", self.workspace());
        let mut marked: Vec<String> = Vec::new();
        for conflict in conflicts {
            let path = conflict.path();
            let (Some(base), Some(ours), Some(theirs)) = (
                base_files.get(path),
                ours_files.get(path),
                theirs_files.get(path),
            ) else {
                continue;
            };
            if !(regular(base.0) && regular(ours.0) && regular(theirs.0)) {
                continue;
            }
            let base_bytes = store.blob_bytes(&base.1)?;
            let ours_bytes = store.blob_bytes(&ours.1)?;
            let theirs_bytes = store.blob_bytes(&theirs.1)?;
            if let Some(text) =
                base_bytes.merge_text_with_markers(&ours_bytes, &theirs_bytes, &ours_label, label)
            {
                fs::write(self.root().join(path), text)?;
                marked.push(path.clone());
            }
        }
        Ok(marked)
    }
}

impl Fail {
    /// The report of a merge from `label` that stopped on `conflicts`.
    pub(crate) fn merge_conflict(
        label: &str,
        conflicts: &[MergeConflict],
        marked: &[String],
    ) -> Fail {
        let detail = conflicts
            .iter()
            .map(|c| format!("  {}", c.reason()))
            .collect::<Vec<_>>()
            .join("\n");
        let next = if marked.is_empty() {
            "our side is kept in each; edit as needed, then run any speedrun command to record the merge"
                .to_string()
        } else {
            format!(
                "conflict markers are written into {}; edit them away, then run any speedrun command to record the merge (or `speedrun merge --abort`)",
                marked.join(", ")
            )
        };
        Fail::new(
            "speedrun::merge-conflict",
            format!("merge from {label} has {} conflict(s)", conflicts.len()),
        )
        .help(format!(
            "the same content changed incompatibly on both sides:\n{detail}\n{next}"
        ))
    }
}
