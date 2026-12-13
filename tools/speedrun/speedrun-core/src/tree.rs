use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};

use crate::error::{Error, Result};
use crate::object::{Object, TreeEntry, MODE_DIR};
use crate::store::{tree_entries, Store};
use crate::ObjectId;

/// A flat working-tree snapshot: slash-separated relative path to
/// `(mode, blob id)`. This is the only shape the snapshot, merge and
/// checkout code moves around; nested trees exist only in the store.
pub type FileMap = BTreeMap<String, (u32, ObjectId)>;

fn valid_path(path: &str) -> Result<()> {
    if path.is_empty() || path.starts_with('/') || path.ends_with('/') {
        return Err(Error::InvalidPath(path.to_string()));
    }
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(Error::InvalidPath(path.to_string()));
        }
    }
    Ok(())
}

/// Build nested tree objects from a flat snapshot and return the root.
pub fn build_tree<S: Store>(store: &mut S, files: &FileMap) -> Result<ObjectId> {
    let (root, objects) = tree_objects(files)?;
    for (_, obj) in &objects {
        store.put(obj)?;
    }
    Ok(root)
}

/// Compute every tree object for a flat snapshot without touching a
/// store, returning the root id and the objects (post-order). The
/// CLI's fast path: hashing the trees purely and comparing the root
/// id against the current head costs no store writes at all when
/// nothing changed — the common case for `status` — and the objects
/// are inserted only when a snapshot is actually created.
///
/// No path strings are cloned and no global sort runs: FileMap
/// iterates in byte order, every directory's files form one
/// contiguous interval in that order (prefix sets are intervals),
/// so grouping by first component at a byte offset over borrowed
/// slices suffices; only the entry names of each finished tree are
/// allocated, and only once.
pub fn tree_objects(files: &FileMap) -> Result<(ObjectId, Vec<(ObjectId, Object)>)> {
    for p in files.keys() {
        valid_path(p)?;
    }
    struct Item<'a> {
        path: &'a str,
        mode: u32,
        id: ObjectId,
    }
    fn build_range(
        items: &[Item<'_>],
        offset: usize,
        objects: &mut Vec<(ObjectId, Object)>,
    ) -> ObjectId {
        let mut entries: Vec<TreeEntry> = Vec::new();
        let mut i = 0;
        while i < items.len() {
            let rest = &items[i].path[offset..];
            let head = rest.split('/').next().unwrap_or("");
            if !rest.contains('/') {
                entries.push(TreeEntry {
                    name: head.to_string(),
                    mode: items[i].mode,
                    id: items[i].id,
                });
                i += 1;
                continue;
            }
            let prefix = alloc::format!("{head}/");
            let mut j = i + 1;
            while j < items.len() && items[j].path[offset..].starts_with(&prefix) {
                j += 1;
            }
            let sub_id = build_range(&items[i..j], offset + head.len() + 1, objects);
            entries.push(TreeEntry {
                name: head.to_string(),
                mode: MODE_DIR,
                id: sub_id,
            });
            i = j;
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        let tree = Object::Tree(entries);
        let id = tree.id();
        objects.push((id, tree));
        id
    }
    let items: Vec<Item<'_>> = files
        .iter()
        .map(|(p, (mode, id))| Item {
            path: p.as_str(),
            mode: *mode,
            id: *id,
        })
        .collect();
    let mut objects = Vec::new();
    let root = build_range(&items, 0, &mut objects);
    Ok((root, objects))
}

/// The root tree id for a snapshot, computed without a store. See
/// [`tree_objects`] for why this exists.
pub fn root_tree_id(files: &FileMap) -> Result<ObjectId> {
    Ok(tree_objects(files)?.0)
}

/// Apply a set of leaf changes (modify/add/delete at full paths) to
/// a base tree, updating only the directories on changed paths —
/// the spine-copy the git-import path needs so a one-file commit
/// costs one directory chain, not a full-tree rebuild. `changes`
/// must be consistent (no path both a leaf op and an ancestor of
/// another op); the caller coalesces. Returns the new root id (the
/// empty tree's id when nothing survives).
/// One component-split change for apply_changes' recursion.
type ChangeOp = (Vec<String>, Option<(u32, ObjectId)>);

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

/// Flatten a tree back into a snapshot map.
pub fn flatten<S: Store>(
    store: &mut S,
    tree: &ObjectId,
    prefix: &str,
    out: &mut FileMap,
) -> Result<()> {
    for e in tree_entries(store, tree)? {
        let path = if prefix.is_empty() {
            e.name.clone()
        } else {
            alloc::format!("{prefix}/{}", e.name)
        };
        if e.mode == MODE_DIR {
            flatten(store, &e.id, &path, out)?;
        } else {
            out.insert(path, (e.mode, e.id));
        }
    }
    Ok(())
}

pub fn flatten_root<S: Store>(store: &mut S, tree: &ObjectId) -> Result<FileMap> {
    let mut out = FileMap::new();
    flatten(store, tree, "", &mut out)?;
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Deleted,
    Modified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathChange {
    pub path: String,
    pub kind: ChangeKind,
    pub old: Option<ObjectId>,
    pub new: Option<ObjectId>,
    /// Mode of the new entry, when there is one. `export-git` needs
    /// it for every changed path; carrying it here saves re-reading
    /// the whole new tree just for modes (the diff already read the
    /// entries that name them).
    pub new_mode: Option<u32>,
}

/// Paths that differ between two snapshots. Equal subtrees prune at
/// their root id — their entries are never read — so diffing a large
/// tree after a one-file edit touches only the directories on that
/// file's path. "No conflicts" starts here: nothing outside the
/// changed set is ever rewritten.
pub fn changed_paths<S: Store>(
    store: &mut S,
    old: Option<ObjectId>,
    new: Option<ObjectId>,
) -> Result<Vec<PathChange>> {
    let mut out = Vec::new();
    diff_rec(
        store,
        old.map(|id| (MODE_DIR, id)),
        new.map(|id| (MODE_DIR, id)),
        "",
        &mut out,
    )?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

type Entry = (u32, ObjectId);

fn join_path(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        alloc::format!("{prefix}/{name}")
    }
}

fn diff_rec<S: Store>(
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

fn side_map<S: Store>(store: &mut S, entry: Entry, prefix: &str) -> Result<FileMap> {
    let (mode, id) = entry;
    let mut out = FileMap::new();
    if mode == crate::object::MODE_GITLINK {
        // A gitlink's id names a foreign commit, not a local
        // object: there is nothing to fetch, it is a leaf by fiat.
        out.insert(prefix.to_string(), entry);
        return Ok(out);
    }
    match store.get(&id)? {
        Some(Object::Tree(_)) => flatten(store, &id, prefix, &mut out)?,
        Some(_) => {
            out.insert(prefix.to_string(), (mode, id));
        }
        None => return Err(Error::Missing(id)),
    }
    Ok(out)
}
