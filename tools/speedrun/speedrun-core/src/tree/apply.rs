//! Editing a stored tree in place: only the spines a change touches
//! are rebuilt.

use crate::error::Result;
use crate::object::{Object, TreeEntry, MODE_DIR};
use crate::store::{tree_entries, Store};
use crate::ObjectId;
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// Apply a set of leaf changes (modify/add/delete at full paths) to
/// a base tree, updating only the directories on changed paths —
/// the spine-copy the git-import path needs so a one-file commit
/// costs one directory chain, not a full-tree rebuild. `changes`
/// must be consistent (no path both a leaf op and an ancestor of
/// another op); the caller coalesces. Returns the new root id (the
/// empty tree's id when nothing survives).
/// One component-split change for apply_changes' recursion.
pub(crate) type ChangeOp = (Vec<String>, Option<(u32, ObjectId)>);

pub fn apply_changes<S: Store>(
    store: &mut S,
    base: Option<ObjectId>,
    changes: &[(String, Option<(u32, ObjectId)>)],
) -> Result<ObjectId> {
    fn rec<S: Store>(
        store: &mut S,
        base: Option<ObjectId>,
        ops: &[ChangeOp],
    ) -> Result<Option<ObjectId>> {
        let base_entries: Vec<TreeEntry> = match base {
            Some(id) => tree_entries(store, &id)?,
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
                Some(e) if e.mode == MODE_DIR => Some(e.id),
                _ => None,
            };
            if base_sub.is_none() && sub_ops.iter().all(|(_, op)| op.is_none()) {
                // Deleting below a file or a missing directory deletes
                // nothing; without this the file itself was dropped.
                i = j;
                continue;
            }
            let new_sub = rec(store, base_sub, &sub_ops)?;
            match new_sub {
                Some(id) => {
                    let e = TreeEntry {
                        name: head,
                        mode: MODE_DIR,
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
        store.put_known(id, &tree)?;
        Ok(Some(id))
    }
    let mut ops: Vec<ChangeOp> = changes
        .iter()
        .map(|(p, op)| (p.split('/').map(ToString::to_string).collect(), *op))
        .collect();
    ops.sort_by(|a, b| a.0.cmp(&b.0));
    let root = rec(store, base, &ops)?;
    match root {
        Some(id) => Ok(id),
        None => {
            let empty = Object::Tree(Vec::new());
            let id = empty.id();
            store.put_known(id, &empty)?;
            Ok(id)
        }
    }
}
