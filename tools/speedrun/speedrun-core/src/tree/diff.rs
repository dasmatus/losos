//! The recursive walk behind `changed_paths`: equal subtrees are
//! skipped by id without being read.

use super::*;
use crate::error::Result;
use crate::object::MODE_DIR;
use crate::store::{tree_entries, Store};
use alloc::{string::ToString, vec::Vec};

pub(crate) fn diff_rec<S: Store>(
    store: &mut S,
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
        if om != MODE_DIR && nm != MODE_DIR {
            out.push(PathChange {
                path: prefix.to_string(),
                kind: ChangeKind::Modified,
                old: Some(oid),
                new: Some(nid),
                new_mode: Some(nm),
            });
            return Ok(());
        }
    }
    if let (Some((_, o)), Some((_, n))) = (old, new) {
        if let (Ok(oe), Ok(ne)) = (tree_entries(store, &o), tree_entries(store, &n)) {
            // Two-pointer merge over the sorted entries: linear, no
            // name set, no per-name linear search.
            let (mut i, mut j) = (0usize, 0usize);
            while i < oe.len() || j < ne.len() {
                let (oent, nent) = (oe.get(i), ne.get(j));
                match (oent, nent) {
                    (Some(a), Some(b)) if a.name == b.name => {
                        if a.mode != b.mode || a.id != b.id {
                            let path = join_path(prefix, &a.name);
                            diff_rec(
                                store,
                                Some((a.mode, a.id)),
                                Some((b.mode, b.id)),
                                &path,
                                out,
                            )?;
                        }
                        i += 1;
                        j += 1;
                    }
                    (Some(a), Some(b)) if a.name < b.name => {
                        let path = join_path(prefix, &a.name);
                        diff_rec(store, Some((a.mode, a.id)), None, &path, out)?;
                        i += 1;
                    }
                    (Some(a), None) => {
                        let path = join_path(prefix, &a.name);
                        diff_rec(store, Some((a.mode, a.id)), None, &path, out)?;
                        i += 1;
                    }
                    (_, Some(b)) => {
                        let path = join_path(prefix, &b.name);
                        diff_rec(store, None, Some((b.mode, b.id)), &path, out)?;
                        j += 1;
                    }
                    (None, None) => break,
                }
            }
            return Ok(());
        }
    }
    // One side missing, or the type changed under this path: fall
    // back to leaf comparison of whatever is below each side.
    let old_map = match old {
        Some(e) => side_map(store, e, prefix)?,
        None => FileMap::new(),
    };
    let new_map = match new {
        Some(e) => side_map(store, e, prefix)?,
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
        use core::cmp::Ordering::*;
        match ord {
            Less => {
                let (p, e) = oi.next().unwrap();
                out.push(PathChange {
                    path: p.clone(),
                    kind: ChangeKind::Deleted,
                    old: Some(e.1),
                    new: None,
                    new_mode: None,
                });
            }
            Greater => {
                let (p, e) = ni.next().unwrap();
                out.push(PathChange {
                    path: p.clone(),
                    kind: ChangeKind::Added,
                    old: None,
                    new: Some(e.1),
                    new_mode: Some(e.0),
                });
            }
            Equal => {
                let (p, o) = oi.next().unwrap();
                let (_, n) = ni.next().unwrap();
                if o != n {
                    out.push(PathChange {
                        path: p.clone(),
                        kind: ChangeKind::Modified,
                        old: Some(o.1),
                        new: Some(n.1),
                        new_mode: Some(n.0),
                    });
                }
            }
        }
    }
    Ok(())
}
