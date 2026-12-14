//! Building, flattening, diffing and editing trees.

use crate::fixtures::*;
use std::collections::{BTreeMap, BTreeSet};

use speedrun_core::hash::ObjectId;
use speedrun_core::object::{MODE_EXEC, MODE_FILE};
use speedrun_core::store::{blob_from_data, MemoryStore};
use speedrun_core::tree::{
    apply_changes, build_tree, changed_paths, flatten_root, root_tree_id, tree_objects, ChangeKind,
    FileMap,
};
use speedrun_core::Store;
use tear_pbt::prelude::*;

#[tear_pbt::test]
fn trees_flatten_back_to_their_file_map() {
    property(file_map_gen(), |_cx, files| {
        let mut store = MemoryStore::new();
        let map = files_of(&mut store, &files);
        let root = build_tree(&mut store, &map).unwrap();
        let flat = flatten_root(&mut store, &root).unwrap();
        prop_assert_eq!(flat, map);
    })
    .check();
}

#[tear_pbt::test]
fn changed_paths_is_the_difference_of_the_two_maps() {
    property((file_map_gen(), file_map_gen()), |cx, (old, new)| {
        let mut store = MemoryStore::new();
        let (om, nm) = (files_of(&mut store, &old), files_of(&mut store, &new));
        let (ot, nt) = (
            build_tree(&mut store, &om).unwrap(),
            build_tree(&mut store, &nm).unwrap(),
        );
        let changes = changed_paths(&mut store, Some(ot), Some(nt)).unwrap();
        let got: Vec<(String, ChangeKind)> = changes
            .iter()
            .map(|c| (c.path.clone(), c.kind.clone()))
            .collect();
        let paths: BTreeSet<&String> = om.keys().chain(nm.keys()).collect();
        let mut want = Vec::new();
        for p in paths {
            match (om.get(p), nm.get(p)) {
                (None, Some(_)) => want.push((p.clone(), ChangeKind::Added)),
                (Some(_), None) => want.push((p.clone(), ChangeKind::Deleted)),
                (Some(a), Some(b)) if a != b => want.push((p.clone(), ChangeKind::Modified)),
                _ => {}
            }
        }
        cx.collect(if want.is_empty() {
            "no change"
        } else {
            "changes"
        });
        prop_assert_eq!(got, want);
    })
    .check();
}

#[tear_pbt::test]
fn a_mode_only_change_is_a_modification_with_the_new_mode() {
    property(gens::bytes_len(0..=32), |_cx, data| {
        let mut store = MemoryStore::new();
        let blob = blob_from_data(&mut store, &data).unwrap();
        let plain = FileMap::from([("run.sh".to_string(), (MODE_FILE, blob))]);
        let exec = FileMap::from([("run.sh".to_string(), (MODE_EXEC, blob))]);
        let t1 = build_tree(&mut store, &plain).unwrap();
        let t2 = build_tree(&mut store, &exec).unwrap();
        let changes = changed_paths(&mut store, Some(t1), Some(t2)).unwrap();
        prop_assert_eq!(changes.len(), 1);
        prop_assert_eq!(changes[0].kind.clone(), ChangeKind::Modified);
        prop_assert_eq!(changes[0].new_mode, Some(MODE_EXEC));
        prop_assert_eq!(changes[0].new, Some(blob));
    })
    .check();
}

#[tear_pbt::test]
fn pure_tree_ids_match_the_stored_build() {
    property(file_map_gen(), |_cx, files| {
        let mut store = MemoryStore::new();
        let map = files_of(&mut store, &files);
        let (pure_root, objects) = tree_objects(&map).unwrap();
        prop_assert_eq!(root_tree_id(&map).unwrap(), pure_root);
        prop_assert_eq!(build_tree(&mut store, &map).unwrap(), pure_root);
        // The pure objects alone rebuild the same root in a fresh store.
        let mut fresh = MemoryStore::new();
        for (id, obj) in &objects {
            prop_assert_eq!(fresh.put(obj).unwrap(), *id);
        }
        prop_assert_eq!(
            flatten_root(&mut fresh, &pure_root).unwrap().len(),
            map.len()
        );
    })
    .check();
}

/// Paths for incremental updates, including a file that becomes a
/// directory (`a/top.txt` → `a/top.txt/inside.txt`).
pub(crate) const CHANGE_PATHS: [&str; 6] = [
    "a/b/c.txt",
    "a/b/deep/new.txt",
    "a/top.txt",
    "a/top.txt/inside.txt",
    "solo.txt",
    "z/last.txt",
];

pub(crate) fn valid_tree(map: &BTreeMap<String, Vec<u8>>) -> bool {
    map.keys()
        .all(|p| !map.keys().any(|q| q.starts_with(&format!("{p}/"))))
}

#[tear_pbt::test(runs = 200)]
fn apply_changes_builds_the_same_root_as_a_full_rebuild() {
    let base = gens::vec(
        gens::tuple((gens::usize_range(0..=5), gens::u8_range(0..=2))),
        0..=6,
    );
    // Each change: a path and new content, or None for a deletion.
    let changes = gens::vec(
        gens::tuple((
            gens::usize_range(0..=5),
            gens::option(gens::u8_range(0..=2)),
        )),
        0..=5,
    );
    property((base, changes), |cx, (base, changes)| {
        let base: BTreeMap<String, Vec<u8>> = base
            .into_iter()
            .map(|(p, v)| (CHANGE_PATHS[p].to_string(), vec![b'0' + v]))
            .collect();
        assume!(valid_tree(&base));
        // Deletions first, then writes, one per path: the order a
        // snapshot hands them over in.
        let mut last: BTreeMap<&str, Option<u8>> = BTreeMap::new();
        for (p, v) in &changes {
            last.insert(CHANGE_PATHS[*p], *v);
        }
        let mut expected = base.clone();
        for (p, v) in &last {
            match v {
                Some(v) => {
                    expected.insert(p.to_string(), vec![b'0' + v]);
                }
                // As in git fast-import, deleting a directory
                // deletes everything under it.
                None => {
                    let under = format!("{p}/");
                    expected.retain(|k, _| k != p && !k.starts_with(&under));
                }
            }
        }
        // A write under a path that stays a file is not a valid tree,
        // and apply_changes takes no op on an ancestor of another
        // op's path (its callers coalesce those first).
        assume!(valid_tree(&expected));
        assume!(last
            .keys()
            .all(|p| !last.keys().any(|q| q.starts_with(&format!("{p}/")))));
        let mut store = MemoryStore::new();
        let base_map = files_of(&mut store, &base);
        let base_root = build_tree(&mut store, &base_map).unwrap();
        let mut list: Vec<(String, Option<(u32, ObjectId)>)> = Vec::new();
        for p in last.iter().filter(|(_, v)| v.is_none()).map(|(p, _)| p) {
            list.push((p.to_string(), None));
        }
        for (p, v) in last.iter() {
            if let Some(v) = v {
                let id = blob_from_data(&mut store, &[b'0' + v]).unwrap();
                list.push((p.to_string(), Some((MODE_FILE, id))));
            }
        }
        cx.collect(if last.is_empty() { "no-op" } else { "edits" });
        let root = apply_changes(&mut store, Some(base_root), &list).unwrap();
        let want = files_of(&mut store, &expected);
        prop_assert_eq!(root, build_tree(&mut store, &want).unwrap());
    })
    .check();
}
