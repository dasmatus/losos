//! Merging two trees against their base, and what came of it.

use super::*;
use crate::error::Result;
use crate::object::{Object, MODE_DIR};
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

/// Three-way merge of two snapshots against their common ancestor.
///
/// The honest version of "no conflicts": an edit is only a conflict
/// when both sides changed the same content in incompatible ways.
/// Everything else merges by construction —
/// * a path changed on one side only takes that side;
/// * identical changes on both sides are taken once;
/// * a blob both sides edited merges at chunk granularity first
///   (disjoint chunk edits never touch), then at line granularity;
/// * only overlapping chunk-and-line edits, delete-versus-modify and
///   type changes are conflicts, and each is reported by path with
///   the surviving side left in the tree so the worktree stays usable.
pub fn merge_trees<S: Store>(
    store: &mut S,
    base: Option<ObjectId>,
    ours: ObjectId,
    theirs: ObjectId,
) -> Result<MergeOutcome> {
    let mut conflicts = Vec::new();
    let chosen = merge_rec(
        store,
        base.map(|id| (MODE_DIR, id)),
        Some((MODE_DIR, ours)),
        Some((MODE_DIR, theirs)),
        "",
        &mut conflicts,
    )?;
    let tree = match chosen {
        Some((_, id)) => id,
        None => {
            let empty = Object::Tree(Vec::new());
            let id = empty.id();
            store.put_known(id, &empty)?;
            id
        }
    };
    Ok(MergeOutcome { tree, conflicts })
}
