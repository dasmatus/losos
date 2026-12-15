//! Merging two trees against their base, and what came of it.

use super::MergeWalk;
use crate::error::Result;
use crate::object::{Mode, Object};
use crate::store::Store;
use crate::ObjectId;
use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeConflict {
    pub path: String,
    pub reason: String,
}

pub struct MergeOutcome {
    pub tree: ObjectId,
    pub conflicts: Vec<MergeConflict>,
}

pub trait MergeTrees: Store + Sized {
    /// Three-way merge of two snapshots against their common ancestor; only
    /// overlapping edits, delete against modify and type changes conflict.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn merge_trees(
        &mut self,
        base: Option<ObjectId>,
        ours: ObjectId,
        theirs: ObjectId,
    ) -> Result<MergeOutcome> {
        let mut conflicts = Vec::new();
        let chosen = self.merge_rec(
            base.map(|id| (Mode::Dir, id)),
            Some((Mode::Dir, ours)),
            Some((Mode::Dir, theirs)),
            "",
            &mut conflicts,
        )?;
        let tree = if let Some((_, id)) = chosen {
            id
        } else {
            let empty = Object::Tree(Vec::new());
            let id = empty.id();
            self.put_known(id, &empty)?;
            id
        };
        Ok(MergeOutcome { tree, conflicts })
    }
}

impl<S: Store> MergeTrees for S {}
