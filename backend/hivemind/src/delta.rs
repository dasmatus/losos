//! The push from a box that has everything: which of its objects the
//! other box lacks. Run by the home box (or a standby handing its writes
//! back), against what the other box says it holds.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::error::Error;
use crate::hive::Hive;
use crate::id::ObjectId;
use crate::seal::Seal;
use crate::store::Store;

/// What the receiving box holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Receiver {
    /// Whole subtrees: holding a folder means holding all below it.
    /// True of a home box, so a held folder is never walked into.
    Complete,
    /// Any subset, as a lazy standby: every id is checked.
    Partial,
}

impl<S: Store, C: Seal> Hive<S, C> {
    /// The ids under `root` that `holds` says the receiver lacks,
    /// parents before children.
    ///
    /// # Errors
    /// As [`Hive::get`].
    pub fn missing_for(
        &self,
        root: &ObjectId,
        receiver: Receiver,
        holds: &dyn Fn(&ObjectId) -> bool,
    ) -> Result<Vec<ObjectId>, Error> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut stack = alloc::vec![*root];
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            let held = holds(&id);
            if held && receiver == Receiver::Complete {
                continue;
            }
            if !held {
                out.push(id);
            }
            stack.extend(self.get(&id)?.children());
        }
        Ok(out)
    }
}
