//! Editing a stored tree in place: only the spines a change touches
//! are rebuilt.

use super::build::TreePath;
use crate::error::Result;
use crate::object::{Mode, Object, TreeEntry};
use crate::prelude::*;
use crate::store::Store;
use crate::ObjectId;
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// One component-split change for the recursion in `apply_ops`.
pub(crate) type ChangeOp = (Vec<String>, Option<(Mode, ObjectId)>);

pub trait ApplyChanges: Store + Sized {
    /// Applies leaf changes to a base tree, rebuilding only the folders on
    /// changed paths; returns the new root (the empty tree when nothing is left).
    /// # Errors
    /// Fails on a path no tree may hold, or when the store fails.
    fn apply_changes(
        &mut self,
        base: Option<ObjectId>,
        changes: &[(String, Option<(Mode, ObjectId)>)],
    ) -> Result<ObjectId> {
        for (path, _) in changes {
            path.valid_path()?;
        }
        let mut ops: Vec<ChangeOp> = changes
            .iter()
            .map(|(p, op)| (p.split('/').map(ToString::to_string).collect(), *op))
            .collect();
        ops.sort_by(|a, b| a.0.cmp(&b.0));
        let root = self.apply_ops(base, &ops)?;
        if let Some(id) = root {
            Ok(id)
        } else {
            let empty = Object::Tree(Vec::new());
            let id = empty.id();
            self.put_known(id, &empty)?;
            Ok(id)
        }
    }

    /// One level of `apply_changes`: `None` when the directory ends up empty.
    /// # Errors
    /// Fails when the store cannot read or write an object.
    fn apply_ops(&mut self, base: Option<ObjectId>, ops: &[ChangeOp]) -> Result<Option<ObjectId>> {
        let base_entries: Vec<TreeEntry> = match base {
            Some(id) => self.tree_entries(&id)?,
            None => Vec::new(),
        };
        let mut entries = base_entries.clone();
        let mut i = 0;
        while i < ops.len() {
            let head = ops[i].0[0].clone();
            if ops[i].0.len() == 1 {
                match ops[i].1 {
                    Some((mode, id)) => {
                        let e = TreeEntry {
                            name: head,
                            mode,
                            id,
                        };
                        match entries.iter_mut().find(|x| x.name == e.name) {
                            Some(slot) => *slot = e,
                            None => entries.push(e),
                        }
                    }
                    None => entries.retain(|x| x.name != head),
                }
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while j < ops.len() && ops[j].0[0] == head {
                j += 1;
            }
            let sub_ops: Vec<ChangeOp> = ops[i..j]
                .iter()
                .map(|(comps, op)| (comps[1..].to_vec(), *op))
                .collect();
            let existing = entries.iter().find(|x| x.name == head);
            let base_sub = match existing {
                Some(e) if e.mode == Mode::Dir => Some(e.id),
                _ => None,
            };
            if base_sub.is_none() && sub_ops.iter().all(|(_, op)| op.is_none()) {
                // Deleting below a file or a missing directory deletes
                // nothing; without this the file itself was dropped.
                i = j;
                continue;
            }
            let new_sub = self.apply_ops(base_sub, &sub_ops)?;
            match new_sub {
                Some(id) => {
                    let e = TreeEntry {
                        name: head,
                        mode: Mode::Dir,
                        id,
                    };
                    match entries.iter_mut().find(|x| x.name == e.name) {
                        Some(slot) => *slot = e,
                        None => entries.push(e),
                    }
                }
                None => entries.retain(|x| x.name != head),
            }
            i = j;
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        if entries == base_entries {
            return Ok(base);
        }
        if entries.is_empty() {
            return Ok(None);
        }
        let tree = Object::Tree(entries);
        let id = tree.id();
        self.put_known(id, &tree)?;
        Ok(Some(id))
    }
}

impl<S: Store> ApplyChanges for S {}
