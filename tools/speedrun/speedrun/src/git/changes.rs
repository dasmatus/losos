//! One fast-export commit's file changes as tree operations.

use crate::prelude::*;
use std::collections::{BTreeMap, HashMap};

use speedrun_core::gitstream::GitChange;
use speedrun_core::object::Mode;
use speedrun_core::ObjectId;

use crate::error::{Fail, Result};
use crate::repo::FsStore;

/// A path and what it becomes: a mode and object, or gone.
pub(crate) type Op = (String, Option<(Mode, ObjectId)>);

impl FsStore {
    /// The commit's changes, coalesced to the last operation per path,
    /// minus every operation a later one on an ancestor or descendant
    /// path shadows (the sequential `FileMap` application this replaces
    /// let the later operation win wholesale).
    pub(crate) fn tree_ops(
        &mut self,
        blob_marks: &HashMap<u64, ObjectId>,
        changes: &[GitChange],
    ) -> Result<Vec<Op>> {
        let mut by_path: BTreeMap<String, (usize, Option<(Mode, ObjectId)>)> = BTreeMap::new();
        for (idx, change) in changes.iter().enumerate() {
            let (path, op) = self.change_target(blob_marks, change)?;
            by_path.insert(path.clone(), (idx, op));
        }
        let is_ancestor = |a: &str, b: &str| b.strip_prefix(a).is_some_and(|r| r.starts_with('/'));
        Ok(by_path
            .iter()
            .filter(|(path, (idx, _))| {
                !by_path.iter().any(|(other, (oidx, _))| {
                    *oidx > *idx && (is_ancestor(other, path) || is_ancestor(path, other))
                })
            })
            .map(|(path, (_, op))| (path.clone(), *op))
            .collect())
    }

    /// What one change does to its path.
    fn change_target<'c>(
        &mut self,
        blob_marks: &HashMap<u64, ObjectId>,
        change: &'c GitChange,
    ) -> Result<(&'c String, Option<(Mode, ObjectId)>)> {
        Ok(match change {
            GitChange::Modify {
                mode,
                blob_mark,
                path,
            } => {
                let blob = blob_marks.get(blob_mark).copied().ok_or_else(|| {
                    Fail::new(
                        "speedrun::import-git",
                        format!("commit references unknown blob mark :{blob_mark}"),
                    )
                })?;
                (path, Some((*mode, blob)))
            }
            GitChange::Gitlink { sha, path } => {
                (path, Some((Mode::Gitlink, ObjectId::gitlink_id(sha))))
            }
            GitChange::Inline { mode, path, data } => {
                (path, Some((*mode, self.blob_from_data(data)?)))
            }
            GitChange::Delete { path } => (path, None),
        })
    }
}
