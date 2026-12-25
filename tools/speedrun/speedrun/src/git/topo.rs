//! The commits every workspace head reaches, parents first.

use crate::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

use speedrun_core::object::Commit;
use speedrun_core::ObjectId;

use crate::error::Result;
use crate::repo::FsStore;

pub(crate) type NamedHeads = Vec<(String, ObjectId)>;

#[derive(losos_fields::Fields)]
#[fields(get, edit(commits))]
pub(crate) struct Topo {
    /// Every reachable commit, parents before children.
    order: Vec<ObjectId>,
    commits: BTreeMap<ObjectId, Commit>,
    /// The workspace whose branch carries each commit.
    owner: BTreeMap<ObjectId, String>,
}

impl FsStore {
    /// One pass over every workspace head: each commit is read once, claimed
    /// by the first workspace (sorted) that reaches it, and emitted
    /// parents-first from the cache.
    pub(crate) fn topo_cached(&mut self, named_heads: &NamedHeads) -> Result<Topo> {
        let mut commits = BTreeMap::new();
        let mut owner = BTreeMap::new();
        for (name, head) in named_heads {
            let mut stack = vec![*head];
            while let Some(id) = stack.pop() {
                if owner.contains_key(&id) {
                    continue;
                }
                let c = self.commit_of(&id)?;
                stack.extend(c.parents().iter().rev());
                owner.insert(id, name.clone());
                commits.insert(id, c);
            }
        }
        let order = named_heads.parents_first(&commits);
        Ok(Topo {
            order,
            commits,
            owner,
        })
    }
}

pub(crate) trait ParentsFirst {
    fn parents_first(&self, commits: &BTreeMap<ObjectId, Commit>) -> Vec<ObjectId>;
}

impl ParentsFirst for NamedHeads {
    fn parents_first(&self, commits: &BTreeMap<ObjectId, Commit>) -> Vec<ObjectId> {
        let mut seen: BTreeSet<ObjectId> = BTreeSet::new();
        let mut order = Vec::new();
        let mut stack: Vec<(ObjectId, bool)> = self.iter().map(|(_, h)| (*h, false)).collect();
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
                for par in c.parents().iter().rev() {
                    stack.push((*par, false));
                }
            }
        }
        order
    }
}
