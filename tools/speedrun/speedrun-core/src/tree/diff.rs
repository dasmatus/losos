//! The recursive walk behind `changed_paths`: equal subtrees are
//! skipped by id without being read.

use super::{ChangeKind, ChangedPaths, Entry, FileMap, JoinPath, Objects, PathChange};
use crate::error::Result;
use crate::object::{Mode, TreeEntry};
use crate::store::Store;
use alloc::{string::ToString, vec::Vec};
use core::cmp::Ordering::{Equal, Greater, Less};

pub(crate) trait DiffTrees: Store + Sized {
    fn diff_rec(
        &mut self,
        old: Option<Entry>,
        new: Option<Entry>,
        prefix: &str,
        out: &mut Vec<PathChange>,
    ) -> Result<()> {
        if old == new {
            return Ok(());
        }
        // Both leaves: the parent entries already classified them, so
        // no child object needs reading at all.
        if let (Some((om, oid)), Some((nm, nid))) = (old, new) {
            if om != Mode::Dir && nm != Mode::Dir {
                out.push(
                    PathChange::build()
                        .path(prefix.to_string())
                        .kind(ChangeKind::Modified)
                        .old(Some(oid))
                        .new(Some(nid))
                        .new_mode(Some(nm))
                        .done(),
                );
                return Ok(());
            }
        }
        if let (Some((_, o)), Some((_, n))) = (old, new) {
            if let (Ok(oe), Ok(ne)) = (self.tree_entries(&o), self.tree_entries(&n)) {
                self.diff_entries(&oe, &ne, prefix, out)?;
                return Ok(());
            }
        }
        self.diff_leaves(old, new, prefix, out)
    }

    /// Two-pointer merge over the sorted entries of two trees.
    fn diff_entries(
        &mut self,
        oe: &[TreeEntry],
        ne: &[TreeEntry],
        prefix: &str,
        out: &mut Vec<PathChange>,
    ) -> Result<()> {
        // Two-pointer merge over the sorted entries: linear, no
        // name set, no per-name linear search.
        let (mut i, mut j) = (0usize, 0usize);
        while i < oe.len() || j < ne.len() {
            let (oent, nent) = (oe.get(i), ne.get(j));
            match (oent, nent) {
                (Some(a), Some(b)) if *a.name() == *b.name() => {
                    if a.mode() != b.mode() || a.id() != b.id() {
                        let path = prefix.join_path(a.name());
                        self.diff_rec(
                            Some((a.mode(), a.id())),
                            Some((b.mode(), b.id())),
                            &path,
                            out,
                        )?;
                    }
                    i += 1;
                    j += 1;
                }
                (Some(a), Some(b)) if *a.name() < *b.name() => {
                    let path = prefix.join_path(a.name());
                    self.diff_rec(Some((a.mode(), a.id())), None, &path, out)?;
                    i += 1;
                }
                (Some(a), None) => {
                    let path = prefix.join_path(a.name());
                    self.diff_rec(Some((a.mode(), a.id())), None, &path, out)?;
                    i += 1;
                }
                (_, Some(b)) => {
                    let path = prefix.join_path(b.name());
                    self.diff_rec(None, Some((b.mode(), b.id())), &path, out)?;
                    j += 1;
                }
                (None, None) => break,
            }
        }
        Ok(())
    }

    /// Leaf comparison of whatever is below each side, for a missing side
    /// or a type change.
    fn diff_leaves(
        &mut self,
        old: Option<Entry>,
        new: Option<Entry>,
        prefix: &str,
        out: &mut Vec<PathChange>,
    ) -> Result<()> {
        // One side missing, or the type changed under this path: fall
        // back to leaf comparison of whatever is below each side.
        let old_map = match old {
            Some(e) => self.side_map(e, prefix)?,
            None => FileMap::new(),
        };
        let new_map = match new {
            Some(e) => self.side_map(e, prefix)?,
            None => FileMap::new(),
        };
        // Merge-join the two sorted maps instead of collecting a key set.
        let mut oi = old_map.iter().peekable();
        let mut ni = new_map.iter().peekable();
        while oi.peek().is_some() || ni.peek().is_some() {
            let ord = match (oi.peek(), ni.peek()) {
                (Some((ok, _)), Some((nk, _))) => ok.cmp(nk),
                (Some(_), None) => core::cmp::Ordering::Less,
                (None, Some(_)) => core::cmp::Ordering::Greater,
                (None, None) => break,
            };
            match ord {
                Less => {
                    let (p, e) = oi.next().unwrap();
                    out.push(
                        PathChange::build()
                            .path(p.clone())
                            .kind(ChangeKind::Deleted)
                            .old(Some(e.1))
                            .new(None)
                            .new_mode(None)
                            .done(),
                    );
                }
                Greater => {
                    let (p, e) = ni.next().unwrap();
                    out.push(
                        PathChange::build()
                            .path(p.clone())
                            .kind(ChangeKind::Added)
                            .old(None)
                            .new(Some(e.1))
                            .new_mode(Some(e.0))
                            .done(),
                    );
                }
                Equal => {
                    let (p, o) = oi.next().unwrap();
                    let (_, n) = ni.next().unwrap();
                    if o != n {
                        out.push(
                            PathChange::build()
                                .path(p.clone())
                                .kind(ChangeKind::Modified)
                                .old(Some(o.1))
                                .new(Some(n.1))
                                .new_mode(Some(n.0))
                                .done(),
                        );
                    }
                }
            }
        }
        Ok(())
    }
}

impl<S: Store> DiffTrees for S {}
