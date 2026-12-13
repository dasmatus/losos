use alloc::{
    collections::{BTreeSet, VecDeque},
    vec::Vec,
};

use crate::error::Result;
use crate::object::{Object, MODE_DIR, MODE_GITLINK};
use crate::store::{commit_of, Shallow, Store};
use crate::ObjectId;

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
enum Hint {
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
fn walk<S: Store>(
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

/// Ancestor snapshot ids of `head`, including itself.
pub fn ancestors<S: Store>(store: &mut S, head: ObjectId) -> Result<BTreeSet<ObjectId>> {
    let mut seen = BTreeSet::new();
    let mut stack = alloc::vec![head];
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        stack.extend(commit_of(store, &id)?.parents);
    }
    Ok(seen)
}

pub fn is_ancestor<S: Store>(store: &mut S, anc: ObjectId, desc: ObjectId) -> Result<bool> {
    // Early exit: the common push check (remote head is the parent
    // or an ancestor) usually succeeds within a few steps, and
    // materialising the whole ancestor set just to test membership
    // wasted a full history walk every time.
    let mut seen = BTreeSet::new();
    let mut stack = alloc::vec![desc];
    while let Some(id) = stack.pop() {
        if id == anc {
            return Ok(true);
        }
        if seen.insert(id) {
            for p in commit_of(store, &id)?.parents.iter().rev() {
                stack.push(*p);
            }
        }
    }
    Ok(false)
}

/// The nearest common ancestor snapshot of two heads, breadth-first
/// from `b` (parents in recorded order, so the result is
/// deterministic). `None` when the histories are unrelated.
pub fn merge_base<S: Store>(store: &mut S, a: ObjectId, b: ObjectId) -> Result<Option<ObjectId>> {
    let a_ancestors = ancestors(store, a)?;
    let mut seen = BTreeSet::new();
    let mut queue: VecDeque<ObjectId> = VecDeque::new();
    queue.push_back(b);
    while let Some(id) = queue.pop_front() {
        if !seen.insert(id) {
            continue;
        }
        if a_ancestors.contains(&id) {
            return Ok(Some(id));
        }
        queue.extend(commit_of(store, &id)?.parents);
    }
    Ok(None)
}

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

fn tree_entries<S: Store>(store: &mut S, id: &ObjectId) -> Result<Vec<crate::TreeEntry>> {
    match store.get(id)? {
        Some(Object::Tree(entries)) => Ok(entries),
        Some(_) => Err(crate::error::Error::Corrupt("expected a tree")),
        None => Err(crate::error::Error::Missing(*id)),
    }
}

fn blob_chunks<S: Store>(store: &mut S, id: &ObjectId) -> Result<Vec<ObjectId>> {
    match get_shallow_or_err(store, id)? {
        Shallow::Full(Object::Blob(chunks)) => Ok(chunks),
        _ => Err(crate::error::Error::Corrupt("expected a blob")),
    }
}

fn tree_delta<S: Store>(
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

fn get_shallow_or_err<S: Store>(store: &mut S, id: &ObjectId) -> Result<Shallow> {
    store
        .get_shallow(id)?
        .ok_or(crate::error::Error::Missing(*id))
}
