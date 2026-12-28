//! Shared fixtures: deterministic bytes, stores, snapshots and the
//! generators most properties draw from.

use speedrun_core::prelude::*;
use std::collections::BTreeMap;

use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Mode, Object};
use speedrun_core::store::MemoryStore;
use speedrun_core::tree::FileMap;
use speedrun_core::Store;
use tear_pbt::prelude::*;

/// Deterministic bytes (an LCG), so a case is a seed and a length
/// rather than megabytes of recorded choices.
pub(crate) fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33).to_le_bytes()[0]
        })
        .collect()
}

pub(crate) fn files_of(store: &mut MemoryStore, files: &BTreeMap<String, Vec<u8>>) -> FileMap {
    let mut map = FileMap::new();
    for (path, data) in files {
        let id = store.blob_from_data(data).unwrap();
        map.insert(path.clone(), (Mode::File, id));
    }
    map
}

pub(crate) fn snapshot(
    store: &mut MemoryStore,
    files: &BTreeMap<String, Vec<u8>>,
    parents: &[ObjectId],
) -> ObjectId {
    let map = files_of(store, files);
    let tree = store.build_tree(&map).unwrap();
    store
        .put(&Object::Commit(
            Commit::build()
                .tree(tree)
                .parents(parents.to_vec())
                .message("snap".into())
                .author("test".into())
                .time(1_700_000_000)
                .git(None)
                .done(),
        ))
        .unwrap()
}

pub(crate) fn one_file(path: &str, data: &[u8]) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(path.to_string(), data.to_vec())])
}

pub(crate) fn tree_of(store: &mut MemoryStore, commit: ObjectId) -> ObjectId {
    match store.get(&commit).unwrap().unwrap() {
        Object::Commit(c) => c.tree(),
        other => panic!("not a commit: {other:?}"),
    }
}

pub(crate) fn merge3(
    store: &mut MemoryStore,
    base: ObjectId,
    ours: ObjectId,
    theirs: ObjectId,
) -> speedrun_core::merge::MergeOutcome {
    let (bt, ot, tt) = (
        tree_of(store, base),
        tree_of(store, ours),
        tree_of(store, theirs),
    );
    store.merge_trees(Some(bt), ot, tt).unwrap()
}

pub(crate) fn read_path(store: &mut MemoryStore, tree: ObjectId, path: &str) -> Option<Vec<u8>> {
    let flat = store.flatten_root(&tree).unwrap();
    flat.get(path).map(|(_, id)| store.blob_bytes(id).unwrap())
}

/// Leaf paths that never put a file where another needs a directory,
/// with names whose byte order and tree order disagree ('-' < '/').
pub(crate) enum Paths {}

impl Paths {
    pub(crate) fn all() -> [&'static str; 8] {
        [
            "a/b/c.txt",
            "a/top.txt",
            "a-b.txt",
            "a.txt",
            "z.txt",
            "new.txt",
            "q/r/s.txt",
            "a/b/d e.txt",
        ]
    }
}

/// A small file map: a subset of `Paths::all()`, each with short content
/// drawn from a few values so equal blobs come up often.
pub(crate) fn file_map_gen() -> Gen<BTreeMap<String, Vec<u8>>> {
    gens::vec(
        gens::tuple((
            gens::usize_range(0..=Paths::all().len() - 1),
            gens::u8_range(0..=3),
        )),
        0..=Paths::all().len(),
    )
    .map(|picks| {
        picks
            .into_iter()
            .map(|(p, v)| {
                (
                    Paths::all()[p].to_string(),
                    format!("content {v}\n").into_bytes(),
                )
            })
            .collect()
    })
}

pub(crate) fn lines_text(lines: &[String]) -> Vec<u8> {
    let mut text = Vec::new();
    for l in lines {
        text.extend_from_slice(l.as_bytes());
        text.push(b'\n');
    }
    text
}

/// Base lines from a small vocabulary (repeats happen, which is what
/// makes a line diff ambiguous).
pub(crate) fn base_lines_gen() -> Gen<Vec<String>> {
    gens::vec(gens::u8_range(0..=5).map(|n| format!("l{n}")), 4..=10)
}
