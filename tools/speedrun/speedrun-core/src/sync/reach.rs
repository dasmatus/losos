//! Everything a set of commits or a tree reaches.

use super::*;
use crate::error::Result;
use crate::object::{Object, MODE_DIR};
use crate::store::{Shallow, Store};
use crate::ObjectId;
use alloc::{collections::BTreeSet, vec::Vec};

/// Every object reachable from any of `roots`, traversed once:
/// shared ancestors, trees, blobs and chunks are expanded a single
/// time across all roots (clone/verify/gc pay per-workspace walks
/// otherwise). Roots may be commits, trees, blobs or chunks.
pub fn reachable_multi<S: Store>(store: &mut S, roots: &[ObjectId]) -> Result<BTreeSet<ObjectId>> {
    let (seen, _) = reachable_present(store, roots, None)?;
    Ok(seen)
}

/// Like [`reachable_multi`] but against a known-present set: ids
/// not in `present` (when given) are reported missing instead of
/// erroring, and are not expanded. `verify` uses this so a missing
/// object produces its report rather than aborting it.
pub fn reachable_present<S: Store>(
    store: &mut S,
    roots: &[ObjectId],
    present: Option<&BTreeSet<ObjectId>>,
) -> Result<(BTreeSet<ObjectId>, BTreeSet<ObjectId>)> {
    let hints: Vec<(ObjectId, Hint)> = roots.iter().map(|r| (*r, Hint::Unknown)).collect();
    let (order, missing) = walk(store, &hints, present)?;
    Ok((order.into_iter().collect(), missing))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hint {
    Unknown,
    Commit,
    Tree,
    Blob,
    Chunk,
}

/// Kind-directed traversal: children are pushed with the hint their
/// parent's structure already guarantees (blob children are chunks,
/// tree entries split by mode, commit tree/parents by position), so
/// chunk leaves are membership-checked without ever opening them —
/// planning a 47k-object push used to read and discard every
/// chunk's payload (measured ~10x plan time). Hints only skip
/// reads; anything not positively known to be a chunk is still
/// decoded and dispatched on its actual kind, so a corrupt or
/// mis-typed store errors exactly as the unhinted walk did.
/// Returns first-reached order plus missing (present-filtered) ids.
pub(crate) fn walk<S: Store>(
    store: &mut S,
    roots: &[(ObjectId, Hint)],
    present: Option<&BTreeSet<ObjectId>>,
) -> Result<(Vec<ObjectId>, BTreeSet<ObjectId>)> {
    let mut seen = BTreeSet::new();
    let mut order: Vec<ObjectId> = Vec::new();
    let mut missing = BTreeSet::new();
    let mut stack: Vec<(ObjectId, Hint)> = roots.iter().rev().copied().collect();
    while let Some((id, hint)) = stack.pop() {
        if let Some(present) = present {
            if !present.contains(&id) {
                missing.insert(id);
                continue;
            }
        }
        if !seen.insert(id) {
            continue;
        }
        order.push(id);
        if hint == Hint::Chunk {
            continue;
        }
        match get_shallow_or_err(store, &id)? {
            Shallow::Chunk => {}
            Shallow::Full(Object::Commit(c)) => {
                stack.push((c.tree, Hint::Tree));
                for par in c.parents.iter().rev() {
                    stack.push((*par, Hint::Commit));
                }
            }
            Shallow::Full(Object::Tree(entries)) => {
                for e in entries.iter().rev() {
                    let h = if e.mode == MODE_DIR {
                        Hint::Tree
                    } else {
                        Hint::Blob
                    };
                    stack.push((e.id, h));
                }
            }
            Shallow::Full(Object::Blob(chunks)) => {
                for c in chunks.iter().rev() {
                    stack.push((*c, Hint::Chunk));
                }
            }
            Shallow::Full(_) => {}
        }
    }
    Ok((order, missing))
}

/// Every object reachable from a snapshot: the commit, its tree
/// recursively, every blob and chunk below it, and all ancestors.
/// This set is the unit of sync accounting — a push plans against
/// the remote's reachable set, not against file names, so an object
/// the remote already holds (from any workspace or clone sharing the
/// store layout) is never sent twice.
pub fn reachable<S: Store>(store: &mut S, head: ObjectId) -> Result<BTreeSet<ObjectId>> {
    reachable_multi(store, &[head])
}

/// Every object under a tree (blobs, chunks, subtrees), for pinning
/// non-snapshot trees such as cached artifacts in the same store.
pub fn reachable_tree<S: Store>(store: &mut S, tree: ObjectId) -> Result<BTreeSet<ObjectId>> {
    reachable_multi(store, &[tree])
}
