//! The recursive three-way walk over tree entries.

use super::{MergeConflict, MergeEntries, Objects};
use crate::error::Result;
use crate::object::{Mode, Object, TreeEntry};
use crate::store::Store;
use crate::ObjectId;
use alloc::{string::ToString, vec::Vec};

pub(crate) type Entry = (Mode, ObjectId);

pub(crate) trait MergeWalk: Store + Sized {
    /// Recursive three-way merge with equal-subtree pruning: an
    /// unchanged (or identically changed) directory is accepted by id
    /// without reading it, so a merge touches only directories on
    /// contested paths — the flatten-everything shape re-read and
    /// rebuilt all three trees even for a one-line conflict.
    fn merge_rec(
        &mut self,
        base: Option<Entry>,
        ours: Option<Entry>,
        theirs: Option<Entry>,
        path: &str,
        conflicts: &mut Vec<MergeConflict>,
    ) -> Result<Option<Entry>> {
        if ours == theirs {
            return Ok(ours);
        }
        if base == ours {
            return Ok(theirs);
        }
        if base == theirs {
            return Ok(ours);
        }
        let all_dirs = [base, ours, theirs]
            .iter()
            .all(|e| e.is_none() || e.map(|x| x.0) == Some(Mode::Dir));
        if all_dirs {
            let mut entries_of = |e: &Option<Entry>| -> Result<Vec<TreeEntry>> {
                match e {
                    Some((_, id)) => self.tree_entries(id),
                    None => Ok(Vec::new()),
                }
            };
            let (be, oe, te) = (entries_of(&base)?, entries_of(&ours)?, entries_of(&theirs)?);
            let mut out: Vec<TreeEntry> = Vec::new();
            let (mut i, mut j, mut k) = (0usize, 0usize, 0usize);
            while i < be.len() || j < oe.len() || k < te.len() {
                let name: &str = [be.get(i), oe.get(j), te.get(k)]
                    .iter()
                    .flatten()
                    .map(|e| e.name().as_str())
                    .min()
                    .unwrap();
                let take = |list: &[TreeEntry], idx: &mut usize| -> Option<Entry> {
                    match list.get(*idx) {
                        Some(e) if *e.name() == name => {
                            *idx += 1;
                            Some((e.mode(), e.id()))
                        }
                        _ => None,
                    }
                };
                let (b, o, t) = (take(&be, &mut i), take(&oe, &mut j), take(&te, &mut k));
                let child_path = if path.is_empty() {
                    name.to_string()
                } else {
                    alloc::format!("{path}/{name}")
                };
                if let Some((mode, id)) = self.merge_rec(b, o, t, &child_path, conflicts)? {
                    out.push(
                        TreeEntry::build()
                            .name(name.to_string())
                            .mode(mode)
                            .id(id)
                            .done(),
                    );
                }
            }
            if out.is_empty() {
                return Ok(None);
            }
            if out == oe {
                return Ok(ours);
            }
            if out == te {
                return Ok(theirs);
            }
            let tree = Object::Tree(out);
            let id = tree.id();
            self.put_known(id, &tree)?;
            return Ok(Some((Mode::Dir, id)));
        }
        match self.merge_entry(path, base, ours, theirs) {
            Ok(entry) => Ok(entry),
            Err(reason) => {
                conflicts.push(MergeConflict::new(path.to_string(), reason));
                // Keep the modified side (ours if present) so no work
                // is lost while the conflict is reported.
                Ok(ours.or(theirs))
            }
        }
    }
}

impl<S: Store> MergeWalk for S {}
