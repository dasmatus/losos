//! Which objects a receiver lacks: a whole-history plan against
//! what it holds, or a tree delta against a base it already has.

use super::*;
use crate::error::Result;
use crate::object::{Object, MODE_DIR, MODE_GITLINK};
use crate::store::{commit_of, Shallow, Store};
use crate::ObjectId;
use alloc::{collections::BTreeSet, vec::Vec};

/// Plan a transfer: the objects reachable from `head` that `have`
/// does not already store, in first-reached order (snapshot, tree,
/// blobs, chunks, then ancestors). Because files are chunked, a
/// one-line edit plans as the new blob, the couple of chunks it
/// touched, the trees on its path and the snapshot — typically a
/// few KiB where copying the file would send all of it.
pub fn plan_transfer<S: Store>(
    store: &mut S,
    head: ObjectId,
    have: &BTreeSet<ObjectId>,
) -> Result<Vec<ObjectId>> {
    plan_transfer_multi(store, &[head], have)
}

/// Plan a transfer for several heads against one shared traversal:
/// shared ancestors are walked and decoded once, not once per head
/// (clone pays this per remote workspace otherwise).
pub fn plan_transfer_multi<S: Store>(
    store: &mut S,
    heads: &[ObjectId],
    have: &BTreeSet<ObjectId>,
) -> Result<Vec<ObjectId>> {
    let hints: Vec<(ObjectId, Hint)> = heads.iter().map(|h| (*h, Hint::Unknown)).collect();
    let (order, _) = walk(store, &hints, None)?;
    Ok(order.into_iter().filter(|id| !have.contains(id)).collect())
}

/// The objects `head` reaches and `base` does not, read off the trees
/// alone: when `head` descends from `base` along single-parent snapshots,
/// each snapshot's tree is compared with its parent's, and only what
/// differs is listed (the snapshot, the trees on changed paths, changed
/// blobs and the chunks the file at that path did not have). A chunk
/// shared with some other file may be listed; the destination skips
/// what it already holds.
///
/// A push to a remote whose head is `base` needs no scan of the remote
/// and no walk of the whole history: `plan_transfer` paid both on every
/// push, which made a one-line push of a large tree slower than git's.
/// `None` when the range has a merge, a root, or more than `max_commits`
/// snapshots before `base`; the caller then plans with `plan_transfer`.
pub fn plan_delta<S: Store>(
    store: &mut S,
    head: ObjectId,
    base: ObjectId,
    max_commits: usize,
) -> Result<Option<Vec<ObjectId>>> {
    let mut range: Vec<(ObjectId, ObjectId, ObjectId)> = Vec::new();
    let mut cur = head;
    while cur != base {
        if range.len() >= max_commits {
            return Ok(None);
        }
        let c = commit_of(store, &cur)?;
        let [parent] = c.parents[..] else {
            return Ok(None);
        };
        range.push((cur, c.tree, parent));
        cur = parent;
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut parent_tree = None;
    // Oldest first, so the parent's tree is the one read a step before.
    for (id, tree, parent) in range.into_iter().rev() {
        let old = match parent_tree {
            Some(t) => t,
            None => commit_of(store, &parent)?.tree,
        };
        if seen.insert(id) {
            out.push(id);
        }
        tree_delta(store, tree, Some(old), &mut seen, &mut out)?;
        parent_tree = Some(tree);
    }
    Ok(Some(out))
}

pub(crate) fn tree_entries<S: Store>(
    store: &mut S,
    id: &ObjectId,
) -> Result<Vec<crate::TreeEntry>> {
    match store.get(id)? {
        Some(Object::Tree(entries)) => Ok(entries),
        Some(_) => Err(crate::error::Error::Corrupt("expected a tree")),
        None => Err(crate::error::Error::Missing(*id)),
    }
}

pub(crate) fn blob_chunks<S: Store>(store: &mut S, id: &ObjectId) -> Result<Vec<ObjectId>> {
    match get_shallow_or_err(store, id)? {
        Shallow::Full(Object::Blob(chunks)) => Ok(chunks),
        _ => Err(crate::error::Error::Corrupt("expected a blob")),
    }
}

pub(crate) fn tree_delta<S: Store>(
    store: &mut S,
    new: ObjectId,
    old: Option<ObjectId>,
    seen: &mut BTreeSet<ObjectId>,
    out: &mut Vec<ObjectId>,
) -> Result<()> {
    if Some(new) == old || !seen.insert(new) {
        return Ok(());
    }
    out.push(new);
    let entries = tree_entries(store, &new)?;
    let old_entries = match old {
        Some(o) => tree_entries(store, &o)?,
        None => Vec::new(),
    };
    let by_name: alloc::collections::BTreeMap<&str, &crate::TreeEntry> =
        old_entries.iter().map(|o| (o.name.as_str(), o)).collect();
    for e in &entries {
        let before = by_name.get(e.name.as_str()).copied();
        if before.is_some_and(|b| b.id == e.id && b.mode == e.mode) {
            continue;
        }
        match e.mode {
            MODE_GITLINK => {}
            MODE_DIR => {
                let old_sub = before.filter(|b| b.mode == MODE_DIR).map(|b| b.id);
                tree_delta(store, e.id, old_sub, seen, out)?;
            }
            _ => {
                if before.is_some_and(|b| b.id == e.id) || !seen.insert(e.id) {
                    // Same content, new mode only: the blob is there.
                    continue;
                }
                out.push(e.id);
                // The chunks the file had before are there already: an
                // edit sends only the chunks it disturbed.
                let had: BTreeSet<ObjectId> = match before {
                    Some(b) if b.mode != MODE_DIR && b.mode != MODE_GITLINK => {
                        blob_chunks(store, &b.id)?.into_iter().collect()
                    }
                    _ => BTreeSet::new(),
                };
                for c in blob_chunks(store, &e.id)? {
                    if !had.contains(&c) && seen.insert(c) {
                        out.push(c);
                    }
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn get_shallow_or_err<S: Store>(store: &mut S, id: &ObjectId) -> Result<Shallow> {
    store
        .get_shallow(id)?
        .ok_or(crate::error::Error::Missing(*id))
}
