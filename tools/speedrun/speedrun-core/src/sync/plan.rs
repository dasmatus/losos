//! Which objects a receiver lacks: a whole-history plan against
//! what it holds, or a tree delta against a base it already has.

use super::{Hint, Objects, Reach};
use crate::error::Result;
use crate::object::Mode;
use crate::store::Store;
use crate::ObjectId;
use alloc::{collections::BTreeSet, vec::Vec};

pub trait TransferPlan: Store + Sized {
    /// The objects `head` reaches that `have` lacks, in first-reached order:
    /// a one-line edit sends its blob, chunks, tree path and snapshot.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn plan_transfer(
        &mut self,
        head: ObjectId,
        have: &BTreeSet<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        self.plan_transfer_multi(&[head], have)
    }

    /// Plan a transfer for several heads against one shared traversal:
    /// shared ancestors are walked and decoded once, not once per head
    /// (clone pays this per remote workspace otherwise).
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn plan_transfer_multi(
        &mut self,
        heads: &[ObjectId],
        have: &BTreeSet<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        let hints: Vec<(ObjectId, Hint)> = heads.iter().map(|h| (*h, Hint::Unknown)).collect();
        let (order, _) = self.walk_objects(&hints, None)?;
        Ok(order.into_iter().filter(|id| !have.contains(id)).collect())
    }

    /// What `head` reaches and `base` does not, from tree diffs along a
    /// single-parent line; `None` past `max_commits` or at a merge or root.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn plan_delta(
        &mut self,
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
            let c = self.commit_of(&cur)?;
            let [parent] = c.parents()[..] else {
                return Ok(None);
            };
            range.push((cur, c.tree(), parent));
            cur = parent;
        }
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        let mut parent_tree = None;
        // Oldest first, so the parent's tree is the one read a step before.
        for (id, tree, parent) in range.into_iter().rev() {
            let old = match parent_tree {
                Some(t) => t,
                None => self.commit_of(&parent)?.tree(),
            };
            if seen.insert(id) {
                out.push(id);
            }
            self.tree_delta(tree, Some(old), &mut seen, &mut out)?;
            parent_tree = Some(tree);
        }
        Ok(Some(out))
    }

    /// The objects of `new` that `old` lacks, walking changed subtrees only.
    /// # Errors
    /// Fails when the store cannot read an object.
    fn tree_delta(
        &mut self,
        new: ObjectId,
        old: Option<ObjectId>,
        seen: &mut BTreeSet<ObjectId>,
        out: &mut Vec<ObjectId>,
    ) -> Result<()> {
        if Some(new) == old || !seen.insert(new) {
            return Ok(());
        }
        out.push(new);
        let entries = self.tree_entries(&new)?;
        let old_entries = match old {
            Some(o) => self.tree_entries(&o)?,
            None => Vec::new(),
        };
        let by_name: alloc::collections::BTreeMap<&str, &crate::TreeEntry> =
            old_entries.iter().map(|o| (o.name().as_str(), o)).collect();
        for e in &entries {
            let before = by_name.get(e.name().as_str()).copied();
            if before.is_some_and(|b| b.id() == e.id() && b.mode() == e.mode()) {
                continue;
            }
            match e.mode() {
                Mode::Gitlink => {}
                Mode::Dir => {
                    let old_sub = before
                        .filter(|b| b.mode() == Mode::Dir)
                        .map(crate::object::TreeEntry::id);
                    self.tree_delta(e.id(), old_sub, seen, out)?;
                }
                _ => {
                    if before.is_some_and(|b| b.id() == e.id()) || !seen.insert(e.id()) {
                        // Same content, new mode only: the blob is there.
                        continue;
                    }
                    out.push(e.id());
                    // The chunks the file had before are there already: an
                    // edit sends only the chunks it disturbed.
                    let had: BTreeSet<ObjectId> = match before {
                        Some(b) if b.mode() != Mode::Dir && b.mode() != Mode::Gitlink => {
                            self.blob_chunks(&b.id())?.into_iter().collect()
                        }
                        _ => BTreeSet::new(),
                    };
                    for c in self.blob_chunks(&e.id())? {
                        if !had.contains(&c) && seen.insert(c) {
                            out.push(c);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl<S: Store> TransferPlan for S {}
