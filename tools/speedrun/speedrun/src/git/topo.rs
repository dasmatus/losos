//! The commits every workspace head reaches, parents first.

use std::collections::{BTreeMap, BTreeSet};

use speedrun_core::object::Commit;
use speedrun_core::ObjectId;

use crate::error::Result;
use crate::repo::{commit_of, FsStore};

pub(crate) type NamedHeads = Vec<(String, ObjectId)>;

pub(crate) struct Topo {
    /// Every reachable commit, parents before children.
    pub(crate) order: Vec<ObjectId>,
    pub(crate) commits: BTreeMap<ObjectId, Commit>,
    /// The workspace whose branch carries each commit.
    pub(crate) owner: BTreeMap<ObjectId, String>,
}

/// One cached pass over every workspace head: each distinct
/// commit is read once, claimed by the first workspace (sorted
/// order) whose history reaches it, and emitted parents-first from
/// the cache. The old shape re-walked the whole history per
/// workspace for ownership, then re-read every commit (and parent)
/// again during emission.
pub(crate) fn topo_cached(store: &mut FsStore, named_heads: &NamedHeads) -> Result<Topo> {
    let mut commits = BTreeMap::new();
    let mut owner = BTreeMap::new();
    for (name, head) in named_heads {
        let mut stack = vec![*head];
        while let Some(id) = stack.pop() {
            if owner.contains_key(&id) {
                continue;
            }
            let c = commit_of(store, id)?;
            stack.extend(c.parents.iter().rev());
            owner.insert(id, name.clone());
            commits.insert(id, c);
        }
    }
    let order = parents_first(named_heads, &commits);
    Ok(Topo {
        order,
        commits,
        owner,
    })
}

fn parents_first(named_heads: &NamedHeads, commits: &BTreeMap<ObjectId, Commit>) -> Vec<ObjectId> {
    let mut seen: BTreeSet<ObjectId> = BTreeSet::new();
    let mut order = Vec::new();
    let mut stack: Vec<(ObjectId, bool)> = named_heads.iter().map(|(_, h)| (*h, false)).collect();
    while let Some((id, expanded)) = stack.pop() {
        if expanded {
            if seen.insert(id) {
                order.push(id);
            }
            continue;
        }
        if seen.contains(&id) {
            continue;
        }
        stack.push((id, true));
        if let Some(c) = commits.get(&id) {
            for par in c.parents.iter().rev() {
                stack.push((*par, false));
            }
        }
    }
    order
}
