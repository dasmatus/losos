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
                    // A gitlink names a commit of another repository,
                    // not an object of this store.
                    if e.mode == MODE_GITLINK {
                        continue;
                    }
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
            Shallow::Full(Object::Tag(t)) => {
                stack.push((t.target, Hint::Unknown));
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

fn get_shallow_or_err<S: Store>(store: &mut S, id: &ObjectId) -> Result<Shallow> {
    store
        .get_shallow(id)?
        .ok_or(crate::error::Error::Missing(*id))
}
