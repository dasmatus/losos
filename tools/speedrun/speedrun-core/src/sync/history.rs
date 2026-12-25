//! Ancestry questions over commit history.

use crate::error::Result;
use crate::prelude::*;
use crate::store::Store;
use crate::ObjectId;
use alloc::collections::{BTreeSet, VecDeque};

pub trait History: Store + Sized {
    /// Ancestor snapshot ids of `head`, including itself.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn ancestors(&mut self, head: ObjectId) -> Result<BTreeSet<ObjectId>> {
        let mut seen = BTreeSet::new();
        let mut stack = alloc::vec![head];
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            stack.extend(self.commit_of(&id)?.parents());
        }
        Ok(seen)
    }

    /// Whether `anc` is `desc` or one of its ancestors.
    /// # Errors
    /// Fails when the store cannot read a snapshot.
    fn is_ancestor(&mut self, anc: ObjectId, desc: ObjectId) -> Result<bool> {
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
                for p in self.commit_of(&id)?.parents().iter().rev() {
                    stack.push(*p);
                }
            }
        }
        Ok(false)
    }

    /// The nearest common ancestor snapshot of two heads, breadth-first
    /// from `b` (parents in recorded order, so the result is
    /// deterministic). `None` when the histories are unrelated.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn merge_base(&mut self, a: ObjectId, b: ObjectId) -> Result<Option<ObjectId>> {
        let a_ancestors = self.ancestors(a)?;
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
            queue.extend(self.commit_of(&id)?.parents());
        }
        Ok(None)
    }
}

impl<S: Store> History for S {}
