//! Properties of speedrun-core: chunking, objects, trees, merge, sync
//! planning, check detection, globs and the git fast-export parser.
//! Each one states a rule for every generated input; the fixed cases
//! the earlier example tests used are pinned with `.example(…)`.

use std::collections::{BTreeMap, BTreeSet};

use speedrun_core::check::{detect, RepoSignals};
use speedrun_core::chunk::{chunk_data, chunk_id, Chunker};
use speedrun_core::gitstream::{
    parse, quote_path, unquote_path, ExportItem, GitChange, StreamParser,
};
use speedrun_core::glob::{glob_match, matches_ignore, IgnoreSet};
use speedrun_core::hash::ObjectId;
use speedrun_core::merge::{has_conflict_markers, merge_text_with_markers, merge_trees};
use speedrun_core::object::{Commit, Object, MODE_EXEC, MODE_FILE};
use speedrun_core::smallvec::{CapacityError, InlineVec};
use speedrun_core::store::{blob_bytes, blob_from_data, MemoryStore};
use speedrun_core::sync::{merge_base, plan_delta, plan_transfer, reachable};
use speedrun_core::tree::{
    apply_changes, build_tree, changed_paths, flatten_root, root_tree_id, tree_objects, ChangeKind,
    FileMap,
};
use speedrun_core::Store;
use tear_pbt::prelude::*;

// ── fixtures ──────────────────────────────────────────────────────

/// Deterministic bytes (an LCG), so a case is a seed and a length
/// rather than megabytes of recorded choices.
fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) as u8
        })
        .collect()
}

fn files_of(store: &mut MemoryStore, files: &BTreeMap<String, Vec<u8>>) -> FileMap {
    let mut map = FileMap::new();
    for (path, data) in files {
        let id = blob_from_data(store, data).unwrap();
        map.insert(path.clone(), (MODE_FILE, id));
    }
    map
}

fn snapshot(
    store: &mut MemoryStore,
    files: &BTreeMap<String, Vec<u8>>,
    parents: &[ObjectId],
) -> ObjectId {
    let map = files_of(store, files);
    let tree = build_tree(store, &map).unwrap();
    store
        .put(&Object::Commit(Commit {
            tree,
            parents: parents.to_vec(),
            message: "snap".into(),
            author: "test".into(),
            time: 1_700_000_000,
        }))
        .unwrap()
}

fn one_file(path: &str, data: &[u8]) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(path.to_string(), data.to_vec())])
}

fn tree_of(store: &mut MemoryStore, commit: ObjectId) -> ObjectId {
    match store.get(&commit).unwrap().unwrap() {
        Object::Commit(c) => c.tree,
        other => panic!("not a commit: {other:?}"),
    }
}

fn merge3(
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
    merge_trees(store, Some(bt), ot, tt).unwrap()
}

fn read_path(store: &mut MemoryStore, tree: ObjectId, path: &str) -> Option<Vec<u8>> {
    let flat = flatten_root(store, &tree).unwrap();
    flat.get(path).map(|(_, id)| blob_bytes(store, id).unwrap())
}

/// Leaf paths that never put a file where another needs a directory,
/// with names whose byte order and tree order disagree ('-' < '/').
const PATHS: [&str; 8] = [
    "a/b/c.txt",
    "a/top.txt",
    "a-b.txt",
    "a.txt",
    "z.txt",
    "new.txt",
    "q/r/s.txt",
    "a/b/d e.txt",
];

/// A small file map: a subset of `PATHS`, each with short content
/// drawn from a few values so equal blobs come up often.
fn file_map_gen() -> Gen<BTreeMap<String, Vec<u8>>> {
    gens::vec(
        gens::tuple((
            gens::usize_range(0..=PATHS.len() - 1),
            gens::u8_range(0..=3),
        )),
        0..=PATHS.len(),
    )
    .map(|picks| {
        picks
            .into_iter()
            .map(|(p, v)| (PATHS[p].to_string(), format!("content {v}\n").into_bytes()))
            .collect()
    })
}

fn lines_text(lines: &[String]) -> Vec<u8> {
    let mut text = Vec::new();
    for l in lines {
        text.extend_from_slice(l.as_bytes());
        text.push(b'\n');
    }
    text
}

/// Base lines from a small vocabulary (repeats happen, which is what
/// makes a line diff ambiguous).
fn base_lines_gen() -> Gen<Vec<String>> {
    gens::vec(gens::u8_range(0..=5).map(|n| format!("l{n}")), 4..=10)
}

// ── chunking and blobs ────────────────────────────────────────────

#[tear_pbt::test(runs = 40)]
fn an_insertion_disturbs_only_nearby_chunks() {
    property(
        (
            gens::u64_range(0..=u64::MAX),
            gens::usize_range(0..=256 * 1024),
            gens::usize_range(1..=200),
        ),
        |_cx, (seed, at, insert_len)| {
            let base = noise(256 * 1024, seed);
            let mut edited = base[..at].to_vec();
            edited.extend(noise(insert_len, seed ^ 0x5eed));
            edited.extend_from_slice(&base[at..]);
            let base_ids: BTreeSet<ObjectId> =
                chunk_data(&base).into_iter().map(|(id, _)| id).collect();
            let fresh = chunk_data(&edited)
                .iter()
                .filter(|(id, _)| !base_ids.contains(id))
                .count();
            // The gear hash resynchronises within a chunk or two of
            // the edit; positional boundaries would disturb ~all 64.
            prop_assert!(fresh <= 4, "{fresh} new chunks for one insertion");
        },
    )
    .example((42, 0, 39))
    .check();
}

#[tear_pbt::test(runs = 60)]
fn blobs_round_trip_their_bytes() {
    property(
        (
            gens::u64_range(0..=u64::MAX),
            gens::usize_range(0..=120_000),
        ),
        |_cx, (seed, len)| {
            let mut store = MemoryStore::new();
            let data = noise(len, seed);
            let id = blob_from_data(&mut store, &data).unwrap();
            prop_assert_eq!(blob_bytes(&mut store, &id).unwrap(), data);
        },
    )
    .example((7, 0))
    .example((7, 100_000))
    .check();
}

#[tear_pbt::test(runs = 60)]
fn every_chunk_id_is_the_hash_of_its_bytes() {
    property(
        (
            gens::u64_range(0..=u64::MAX),
            gens::usize_range(0..=100_000),
        ),
        |_cx, (seed, len)| {
            for (id, bytes) in chunk_data(&noise(len, seed)) {
                prop_assert_eq!(id, chunk_id(&bytes));
            }
            prop_assert_eq!(chunk_id(b""), Object::Chunk(Vec::new()).id());
        },
    )
    .check();
}

#[tear_pbt::test(runs = 60)]
fn streaming_chunker_cuts_where_the_whole_slice_chunker_does() {
    property(
        (
            gens::u64_range(0..=u64::MAX),
            gens::usize_range(0..=300_000),
            gens::usize_range(1..=9_000),
        ),
        |_cx, (seed, len, piece)| {
            let mut store = MemoryStore::new();
            let data = noise(len, seed);
            let expect = blob_from_data(&mut store, &data).unwrap();
            let mut chunker = Chunker::new();
            let mut ids = Vec::new();
            for slice in data.chunks(piece) {
                ids.extend(chunker.feed(slice, |b| store.put_chunk(b)).unwrap());
            }
            ids.extend(chunker.finish(|b| store.put_chunk(b)).unwrap());
            let got = store.put(&Object::Blob(ids)).unwrap();
            prop_assert_eq!(got, expect);
        },
    )
    .example((1, 1024, 7))
    .example((1, 0, 7))
    .check();
}

#[tear_pbt::test]
fn object_ids_round_trip_hex_and_match_their_prefixes() {
    property(
        (gens::bytes_len(0..=64), gens::usize_range(1..=64)),
        |_cx, (bytes, prefix)| {
            let id = ObjectId::from_bytes(&bytes);
            let hex = id.to_hex();
            prop_assert_eq!(ObjectId::from_hex(&hex).unwrap(), id);
            prop_assert!(id.starts_with_hex(&hex[..prefix]));
            prop_assert!(!id.starts_with_hex("zz"));
            // The same bytes as another kind of object have another id.
            let chunk = Object::Chunk(bytes.clone()).id();
            prop_assert_ne!(chunk, Object::Blob(vec![chunk]).id());
        },
    )
    .check();
}

#[tear_pbt::test]
fn gitlink_ids_carry_the_sha_and_nothing_else_does() {
    property(
        (gens::bytes_len(20), gens::bytes_len(0..=40)),
        |_cx, (sha, other)| {
            let sha: [u8; 20] = sha.try_into().unwrap();
            prop_assert_eq!(ObjectId::gitlink_id(&sha).as_gitlink(), Some(sha));
            prop_assert!(ObjectId::from_bytes(&other).as_gitlink().is_none());
        },
    )
    .check();
}

// ── trees ─────────────────────────────────────────────────────────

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
const CHANGE_PATHS: [&str; 6] = [
    "a/b/c.txt",
    "a/b/deep/new.txt",
    "a/top.txt",
    "a/top.txt/inside.txt",
    "solo.txt",
    "z/last.txt",
];

fn valid_tree(map: &BTreeMap<String, Vec<u8>>) -> bool {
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

// ── merge ─────────────────────────────────────────────────────────

#[tear_pbt::test(runs = 300)]
fn one_line_edits_merge_unless_they_hit_the_same_line_differently() {
    property(
        (
            base_lines_gen(),
            gens::usize_range(0..=9),
            gens::usize_range(0..=9),
            gens::constant_from(["X".to_string(), "Y".to_string()]),
            gens::constant_from(["X".to_string(), "Z".to_string()]),
        ),
        |cx, (base, i, j, x, y)| {
            assume!(i < base.len() && j < base.len());
            let mut ours = base.clone();
            ours[i] = x.clone();
            let mut theirs = base.clone();
            theirs[j] = y.clone();
            let mut store = MemoryStore::new();
            let b = snapshot(&mut store, &one_file("f.txt", &lines_text(&base)), &[]);
            let o = snapshot(&mut store, &one_file("f.txt", &lines_text(&ours)), &[b]);
            let t = snapshot(&mut store, &one_file("f.txt", &lines_text(&theirs)), &[b]);
            let out = merge3(&mut store, b, o, t);
            let merged = read_path(&mut store, out.tree, "f.txt").unwrap();
            if i == j && x != y {
                cx.collect("same line, different text");
                prop_assert_eq!(out.conflicts.len(), 1);
                prop_assert_eq!(out.conflicts[0].path.as_str(), "f.txt");
                // Ours survives in the tree while the conflict stands.
                prop_assert_eq!(merged, lines_text(&ours));
            } else {
                cx.collect(if i == j {
                    "identical edits"
                } else {
                    "disjoint edits"
                });
                prop_assert!(out.conflicts.is_empty(), "{:?}", out.conflicts);
                let mut both = base.clone();
                both[j] = y.clone();
                both[i] = x.clone();
                prop_assert_eq!(merged, lines_text(&both));
            }
        },
    )
    .check();
}

#[tear_pbt::test]
fn delete_against_modify_is_a_conflict_that_keeps_the_file() {
    property(
        (file_map_gen(), gens::usize_range(0..=7)),
        |_cx, (files, pick)| {
            assume!(!files.is_empty());
            let victim = files.keys().nth(pick % files.len()).unwrap().clone();
            let mut ours = files.clone();
            ours.remove(&victim);
            let mut theirs = files.clone();
            theirs
                .get_mut(&victim)
                .unwrap()
                .extend_from_slice(b"changed\n");
            let mut store = MemoryStore::new();
            let b = snapshot(&mut store, &files, &[]);
            let o = snapshot(&mut store, &ours, &[b]);
            let t = snapshot(&mut store, &theirs, &[b]);
            let out = merge3(&mut store, b, o, t);
            prop_assert_eq!(out.conflicts.len(), 1);
            prop_assert_eq!(&out.conflicts[0].path, &victim);
            // The modified side survives, so no work is lost silently.
            prop_assert!(read_path(&mut store, out.tree, &victim).is_some());
        },
    )
    .check();
}

#[tear_pbt::test]
fn merge_base_of_two_forks_is_their_fork_point() {
    property(
        (gens::usize_range(1..=4), gens::usize_range(1..=4)),
        |_cx, (left_len, right_len)| {
            let mut store = MemoryStore::new();
            let root = snapshot(&mut store, &one_file("a.txt", b"root"), &[]);
            let mut left = root;
            for n in 0..left_len {
                let text = format!("left {n}");
                left = snapshot(&mut store, &one_file("a.txt", text.as_bytes()), &[left]);
            }
            let mut right = root;
            for n in 0..right_len {
                let text = format!("right {n}");
                right = snapshot(&mut store, &one_file("a.txt", text.as_bytes()), &[right]);
            }
            prop_assert_eq!(merge_base(&mut store, left, right).unwrap(), Some(root));
            prop_assert_eq!(merge_base(&mut store, root, right).unwrap(), Some(root));
            prop_assert_eq!(merge_base(&mut store, left, left).unwrap(), Some(left));
        },
    )
    .check();
}

fn take_side(text: &[u8], ours: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let mut side: Option<bool> = None; // Some(true) in ours, Some(false) in theirs
    for line in text.split_inclusive(|b| *b == b'\n') {
        if line.starts_with(b"<<<<<<< ") {
            side = Some(true);
        } else if line == b"=======\n" && side.is_some() {
            side = Some(false);
        } else if line.starts_with(b">>>>>>> ") {
            side = None;
        } else if side.is_none() || side == Some(ours) {
            out.extend_from_slice(line);
        }
    }
    out
}

#[tear_pbt::test(runs = 300)]
fn conflict_markers_hold_each_side_whole() {
    property(
        (
            base_lines_gen(),
            gens::usize_range(0..=9),
            gens::usize_range(0..=3),
            gens::vec(
                gens::constant_from(["O1".to_string(), "O2".to_string()]),
                0..=3,
            ),
            gens::vec(
                gens::constant_from(["T1".to_string(), "T2".to_string()]),
                0..=3,
            ),
        ),
        |cx, (base, at, span, ours_new, theirs_new)| {
            assume!(at < base.len());
            let end = (at + span).min(base.len());
            // Both sides rewrite the same run of lines differently.
            let rewrite = |new: &[String]| {
                let mut v = base[..at].to_vec();
                v.extend_from_slice(new);
                v.extend_from_slice(&base[end..]);
                lines_text(&v)
            };
            let (b, o, t) = (lines_text(&base), rewrite(&ours_new), rewrite(&theirs_new));
            assume!(o != t && o != b && t != b);
            let text = merge_text_with_markers(&b, &o, &t, "ours", "theirs").unwrap();
            cx.collect(if has_conflict_markers(&text) {
                "marked"
            } else {
                "merged clean"
            });
            if has_conflict_markers(&text) {
                // Taking either side of every block gives that side back.
                prop_assert_eq!(take_side(&text, true), o);
                prop_assert_eq!(take_side(&text, false), t);
            }
            prop_assert!(!has_conflict_markers(&o) && !has_conflict_markers(&t));
        },
    )
    .check();
}

#[tear_pbt::test]
fn disjoint_edits_get_no_markers() {
    property(
        (
            base_lines_gen(),
            gens::usize_range(0..=9),
            gens::usize_range(0..=9),
        ),
        |_cx, (base, i, j)| {
            assume!(i < base.len() && j < base.len() && i != j);
            let mut ours = base.clone();
            ours[i] = "OURS".into();
            let mut theirs = base.clone();
            theirs[j] = "THEIRS".into();
            let text = merge_text_with_markers(
                &lines_text(&base),
                &lines_text(&ours),
                &lines_text(&theirs),
                "o",
                "t",
            )
            .unwrap();
            let mut both = base.clone();
            both[i] = "OURS".into();
            both[j] = "THEIRS".into();
            prop_assert_eq!(text, lines_text(&both));
        },
    )
    .check();
}

#[tear_pbt::test]
fn binary_content_gets_no_markers() {
    property(
        (gens::bytes_len(0..=16), gens::bytes_len(0..=16)),
        |_cx, (a, b)| {
            let mut ours = vec![0u8];
            ours.extend_from_slice(&a);
            let mut theirs = vec![0u8];
            theirs.extend_from_slice(&b);
            prop_assert!(merge_text_with_markers(b"\0", &ours, &theirs, "o", "t").is_none());
        },
    )
    .check();
}

// ── sync planning ─────────────────────────────────────────────────

#[tear_pbt::test(runs = 25)]
fn a_one_line_edit_plans_a_handful_of_objects() {
    property(
        (
            gens::u64_range(0..=u64::MAX),
            gens::usize_range(0..=512 * 1024),
        ),
        |_cx, (seed, at)| {
            let mut store = MemoryStore::new();
            let big = noise(512 * 1024, seed);
            let mut v1_files = one_file("big.bin", &big);
            v1_files.insert("small.txt".into(), b"s\n".to_vec());
            let v1 = snapshot(&mut store, &v1_files, &[]);
            let remote_have = reachable(&mut store, v1).unwrap();

            let mut edited = big[..at].to_vec();
            edited.extend_from_slice(b"inserted line\n");
            edited.extend_from_slice(&big[at..]);
            let mut v2_files = one_file("big.bin", &edited);
            v2_files.insert("small.txt".into(), b"s\n".to_vec());
            let v2 = snapshot(&mut store, &v2_files, &[v1]);
            let plan = plan_transfer(&mut store, v2, &remote_have).unwrap();
            // Snapshot, root tree, the new blob and the disturbed
            // chunks; the whole file would be ~130 objects.
            prop_assert!(plan.len() <= 10, "{} objects planned", plan.len());
            prop_assert!(reachable(&mut store, v2).unwrap().len() > 100);
        },
    )
    .example((99, 0))
    .check();
}

#[tear_pbt::test(runs = 300)]
fn a_delta_plan_sends_what_a_remote_at_the_base_lacks() {
    property(
        (file_map_gen(), gens::vec(file_map_gen(), 0..=4)),
        |_cx, (first, later)| {
            let mut store = MemoryStore::new();
            let base = snapshot(&mut store, &first, &[]);
            let mut head = base;
            for files in &later {
                head = snapshot(&mut store, files, &[head]);
            }
            let plan = plan_delta(&mut store, head, base, 64).unwrap().unwrap();
            let want = reachable(&mut store, head).unwrap();
            let mut remote = reachable(&mut store, base).unwrap();
            // Nothing outside the head's history, and with what the
            // remote holds it is all of that history.
            prop_assert!(plan.iter().all(|id| want.contains(id)));
            remote.extend(plan.iter().copied());
            prop_assert!(want.is_subset(&remote));
            // Ids are listed once, and what plan_transfer would send is
            // all in it.
            let unique: BTreeSet<_> = plan.iter().copied().collect();
            prop_assert_eq!(unique.len(), plan.len());
            let at_base = reachable(&mut store, base).unwrap();
            let full = plan_transfer(&mut store, head, &at_base).unwrap();
            prop_assert!(full.iter().all(|id| unique.contains(id)));
        },
    )
    .check();
}

#[tear_pbt::test]
fn a_delta_plan_gives_up_on_merges_roots_and_long_ranges() {
    property(file_map_gen(), |_cx, files| {
        let mut store = MemoryStore::new();
        let a = snapshot(&mut store, &files, &[]);
        let b = snapshot(&mut store, &one_file("b.txt", b"b"), &[a]);
        let other = snapshot(&mut store, &one_file("o.txt", b"o"), &[]);
        let merged = snapshot(&mut store, &files, &[b, other]);
        prop_assert!(plan_delta(&mut store, merged, a, 64).unwrap().is_none());
        prop_assert!(plan_delta(&mut store, b, other, 64).unwrap().is_none());
        prop_assert!(plan_delta(&mut store, b, a, 0).unwrap().is_none());
        prop_assert_eq!(plan_delta(&mut store, a, a, 0).unwrap(), Some(Vec::new()));
    })
    .check();
}

// ── check detection ───────────────────────────────────────────────

const CHANGED: [(&str, &[&str]); 5] = [
    ("src/main.rs", &["rust-test", "rust-clippy", "rust-fmt"]),
    ("app/x.py", &["python-pytest", "python-ruff"]),
    ("web/a.ts", &["js-test", "js-lint"]),
    ("main.go", &["go-test", "go-vet"]),
    ("notes.md", &[]),
];

#[tear_pbt::test]
fn check_runs_exactly_the_jobs_the_changed_files_need() {
    property(
        gens::vec(gens::usize_range(0..=CHANGED.len() - 1), 0..=6),
        |cx, picks| {
            let signals = RepoSignals {
                manifests: ["Cargo.toml", "pyproject.toml", "package.json", "go.mod"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                scripts: ["pytest", "ruff", "test", "lint"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                package_manager: Some("npm".into()),
                has_tests: true,
                ..RepoSignals::default()
            };
            let changed: Vec<String> = picks.iter().map(|&p| CHANGED[p].0.to_string()).collect();
            let got: Vec<String> = detect(&signals, &changed)
                .into_iter()
                .map(|j| j.id)
                .collect();
            let unique: BTreeSet<&String> = got.iter().collect();
            prop_assert_eq!(unique.len(), got.len(), "a job twice: {got:?}");
            let want: BTreeSet<String> = picks
                .iter()
                .flat_map(|&p| CHANGED[p].1.iter().map(|s| s.to_string()))
                .collect();
            cx.collect(format!("{} job(s)", want.len()));
            prop_assert_eq!(got.into_iter().collect::<BTreeSet<_>>(), want);
        },
    )
    .example(vec![0])
    .example(vec![])
    .check();
}

#[tear_pbt::test]
fn bun_with_a_typecheck_script_typechecks_with_bun() {
    property(gens::usize_range(0..=3), |_cx, extra| {
        let signals = RepoSignals {
            manifests: ["package.json".to_string()].into_iter().collect(),
            scripts: ["test", "lint", "typecheck"]
                .into_iter()
                .map(String::from)
                .collect(),
            package_manager: Some("bun".into()),
            has_tests: true,
            ..RepoSignals::default()
        };
        let mut changed = vec!["web/a.ts".to_string()];
        changed.extend((0..extra).map(|n| format!("web/b{n}.tsx")));
        let jobs = detect(&signals, &changed);
        prop_assert!(jobs
            .iter()
            .any(|j| j.id == "js-typecheck" && j.program == "bun"));
    })
    .check();
}

const PACKAGES: [&str; 3] = ["backend", "tools/x", ""];

#[tear_pbt::test]
fn rust_jobs_run_in_the_package_each_change_belongs_to() {
    property(
        gens::btree_set(gens::usize_range(0..=PACKAGES.len() - 1), 0..=3),
        |_cx, changed_pkgs| {
            let signals = RepoSignals {
                manifests: ["backend/Cargo.toml", "tools/x/Cargo.toml", "Cargo.toml"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
                ..RepoSignals::default()
            };
            let mut changed: Vec<String> = changed_pkgs
                .iter()
                .map(|&p| match PACKAGES[p] {
                    "" => "src/lib.rs".to_string(),
                    pkg => format!("{pkg}/src/lib.rs"),
                })
                .collect();
            changed.push("README.md".into());
            let jobs = detect(&signals, &changed);
            prop_assert_eq!(jobs.len(), 3 * changed_pkgs.len());
            for &p in &changed_pkgs {
                let cwd = match PACKAGES[p] {
                    "" => None,
                    pkg => Some(pkg.to_string()),
                };
                prop_assert_eq!(jobs.iter().filter(|j| j.cwd == cwd).count(), 3);
            }
        },
    )
    .check();
}

// ── globs ─────────────────────────────────────────────────────────

fn word() -> Gen<String> {
    gens::alphanumeric().min_len(1).max_len(6)
}

#[tear_pbt::test]
fn glob_wildcards_match_what_they_stand_for() {
    property((word(), word(), word()), |_cx, (a, b, c)| {
        prop_assert!(glob_match(&a, &a));
        prop_assert!(!glob_match(&a, &format!("{a}x")));
        prop_assert!(glob_match("*", &a) && glob_match("*", ""));
        prop_assert!(glob_match(&format!("*.{b}"), &format!("{a}.{b}")));
        prop_assert!(glob_match(&format!("{a}*{c}"), &format!("{a}{b}{c}")));
        let q = format!("{a}?");
        prop_assert!(glob_match(&q, &format!("{a}z")));
        prop_assert!(!glob_match(&q, &a));
        prop_assert!(glob_match(&format!("**/{c}"), &format!("{a}/{b}/{c}")));
    })
    .check();
}

#[tear_pbt::test]
fn ignore_patterns_match_names_anywhere_and_anchors_at_the_root() {
    property((word(), word(), word()), |_cx, (dir, name, rest)| {
        let deep = format!("{dir}/{name}/{rest}");
        prop_assert!(matches_ignore(&name, &deep));
        // Not a match on a longer name, unless the directory is the name.
        prop_assert_eq!(
            matches_ignore(&name, &format!("{dir}/{name}x")),
            dir == name
        );
        prop_assert!(matches_ignore(&format!("/{name}"), &name));
        // An anchored name misses a nested one, unless the directory
        // is the name itself (then the path sits under it).
        prop_assert_eq!(
            matches_ignore(&format!("/{name}"), &format!("{dir}/{name}")),
            dir == name
        );
        prop_assert!(matches_ignore(
            &format!("{name}/"),
            &format!("{name}/{rest}")
        ));
        prop_assert!(matches_ignore(&format!("{dir}/{name}"), &deep));
        prop_assert!(!matches_ignore(&format!("# {name}"), &name));
        prop_assert!(!matches_ignore("", &name));
    })
    .check();
}

/// Pieces that make every kind of pattern the set compiles: literal
/// names, `*.x`, `x*`, `**/x`, anchored paths, `?`, comments.
const PATTERN_BITS: [&str; 12] = [
    "a", "b", "ab", "*", "?", "/", "**/", ".x", "#", "a/", "/b", "!",
];
const PATH_BITS: [&str; 7] = ["a", "b", "ab", "a.x", "ba", "abx", ""];

fn ignore_pattern() -> Gen<String> {
    gens::vec(gens::usize_range(0..=PATTERN_BITS.len() - 1), 0..=5)
        .map(|picks| picks.into_iter().map(|i| PATTERN_BITS[i]).collect())
}

fn walk_path() -> Gen<String> {
    gens::vec(gens::usize_range(0..=PATH_BITS.len() - 1), 1..=4).map(|picks| {
        picks
            .into_iter()
            .map(|i| PATH_BITS[i])
            .collect::<Vec<_>>()
            .join("/")
    })
}

#[tear_pbt::test(runs = 2000)]
fn a_compiled_ignore_set_matches_what_its_patterns_match_one_by_one() {
    property(
        (gens::vec(ignore_pattern(), 0..=4), walk_path()),
        |_cx, (patterns, path)| {
            let one_by_one = patterns.iter().any(|p| matches_ignore(p, &path));
            prop_assert_eq!(IgnoreSet::new(&patterns).matches(&path), one_by_one);
        },
    )
    .example((vec!["**/target".to_string()], "target".to_string()))
    .example((vec!["**/target".to_string()], "a/target/b".to_string()))
    .example((vec!["/a/b".to_string()], "a/bc".to_string()))
    .example((vec!["a*/b".to_string()], "ab/b/c".to_string()))
    .check();
}

// ── the git fast-export parser ────────────────────────────────────

/// A path git would export: words, spaces and non-ASCII, no NUL.
fn export_path() -> Gen<String> {
    gens::vec(
        gens::constant_from([
            "dir".to_string(),
            "f.txt".to_string(),
            "sp ace".to_string(),
            "é.txt".to_string(),
            "q\"uote".to_string(),
            "tab\there".to_string(),
        ]),
        1..=3,
    )
    .map(|parts| parts.join("/"))
}

#[tear_pbt::test]
fn quoted_paths_unquote_to_themselves() {
    property(export_path(), |_cx, path| {
        prop_assert_eq!(unquote_path(&quote_path(&path)), path);
    })
    .example("sp ace/é.txt".to_string())
    .check();
}

#[derive(Clone, Debug)]
struct StreamCase {
    blobs: Vec<Vec<u8>>,
    paths: Vec<String>,
    gitlink: Option<Vec<u8>>,
    inline: Vec<u8>,
}

fn stream_case() -> Gen<StreamCase> {
    gens::tuple((
        gens::vec(gens::bytes_len(0..=24), 1..=3),
        gens::vec(export_path(), 1..=3),
        gens::option(gens::bytes_len(20)),
        gens::bytes_len(0..=12),
    ))
    .map(|(blobs, paths, gitlink, inline)| StreamCase {
        blobs,
        paths,
        gitlink,
        inline,
    })
}

/// The stream `git fast-export` would write for a case: its blobs,
/// one commit touching each path (and a gitlink and an inline blob),
/// and a merge commit deleting the first path.
fn render(case: &StreamCase) -> Vec<u8> {
    let mut s = Vec::new();
    for (n, blob) in case.blobs.iter().enumerate() {
        s.extend(format!("blob\nmark :{}\ndata {}\n", n + 1, blob.len()).bytes());
        s.extend_from_slice(blob);
        s.push(b'\n');
    }
    let c1 = case.blobs.len() + 1;
    s.extend(
        format!(
            "commit refs/heads/main\nmark :{c1}\nauthor A U Thor <a@x> 1700000000 +0000\ncommitter A U Thor <a@x> 1700000000 +0000\ndata 4\nmsg\n"
        )
        .bytes(),
    );
    for (n, path) in case.paths.iter().enumerate() {
        let mark = n % case.blobs.len() + 1;
        s.extend(format!("M 100644 :{mark} {}\n", quote_path(path)).bytes());
    }
    if let Some(sha) = &case.gitlink {
        let hex: String = sha.iter().map(|b| format!("{b:02x}")).collect();
        s.extend(format!("M 160000 {hex} sub\n").bytes());
    }
    s.extend(format!("M 100644 inline in.txt\ndata {}\n", case.inline.len()).bytes());
    s.extend_from_slice(&case.inline);
    s.extend(b"\n\n");
    s.extend(
        format!(
            "commit refs/heads/main\nmark :{}\nauthor A U Thor <a@x> 1700000100 +0000\ncommitter A U Thor <a@x> 1700000100 +0000\ndata 3\nm2\nfrom :{c1}\nmerge :{c1}\nD {}\n\n",
            c1 + 1,
            quote_path(&case.paths[0])
        )
        .bytes(),
    );
    s
}

#[tear_pbt::test]
fn fast_export_streams_parse_to_what_was_written() {
    property(stream_case(), |_cx, case| {
        let items = parse(&render(&case)).unwrap();
        prop_assert_eq!(items.len(), case.blobs.len() + 2);
        for (n, blob) in case.blobs.iter().enumerate() {
            match &items[n] {
                ExportItem::Blob { mark, data } => {
                    prop_assert_eq!(*mark, n as u64 + 1);
                    prop_assert_eq!(data, blob);
                }
                other => panic!("blob expected: {other:?}"),
            }
        }
        match &items[case.blobs.len()] {
            ExportItem::Commit {
                changes, author, ..
            } => {
                prop_assert_eq!(author.as_ref().unwrap().time, 1_700_000_000);
                let mut want: Vec<GitChange> = case
                    .paths
                    .iter()
                    .enumerate()
                    .map(|(n, p)| GitChange::Modify {
                        mode: 0o100644,
                        blob_mark: (n % case.blobs.len() + 1) as u64,
                        path: p.clone(),
                    })
                    .collect();
                if let Some(sha) = &case.gitlink {
                    want.push(GitChange::Gitlink {
                        sha: sha.clone().try_into().unwrap(),
                        path: "sub".into(),
                    });
                }
                want.push(GitChange::Inline {
                    mode: 0o100644,
                    path: "in.txt".into(),
                    data: case.inline.clone(),
                });
                prop_assert_eq!(changes, &want);
            }
            other => panic!("commit expected: {other:?}"),
        }
        match &items[case.blobs.len() + 1] {
            ExportItem::Commit {
                from,
                merges,
                changes,
                ..
            } => {
                let c1 = case.blobs.len() as u64 + 1;
                prop_assert_eq!(*from, Some(c1));
                prop_assert_eq!(merges, &[c1]);
                prop_assert_eq!(changes.len(), 1);
            }
            other => panic!("merge commit expected: {other:?}"),
        }
    })
    .check();
}

#[tear_pbt::test]
fn the_streaming_parser_agrees_with_the_whole_slice_parse() {
    property(
        (stream_case(), gens::usize_range(1..=64), gens::bool()),
        |cx, (case, piece, on_lines)| {
            let stream = render(&case);
            let expect = parse(&stream).unwrap();
            let pieces: Vec<&[u8]> = if on_lines {
                // Every push ends exactly where the parser wants the
                // next line.
                cx.collect("line-aligned");
                stream.split_inclusive(|b| *b == b'\n').collect()
            } else {
                stream.chunks(piece).collect()
            };
            let mut parser = StreamParser::new();
            let mut got = Vec::new();
            for p in pieces {
                parser.push_data(p);
                while let Some(item) = parser.next_item().unwrap() {
                    got.push(item);
                }
            }
            parser.finish();
            while let Some(item) = parser.next_item().unwrap() {
                got.push(item);
            }
            prop_assert_eq!(got, expect);
        },
    )
    .check();
}

#[tear_pbt::test]
fn a_stream_cut_short_is_an_error_not_a_wait() {
    property(
        (gens::usize_range(1..=64), gens::usize_range(1..=64)),
        |_cx, (declared, have)| {
            assume!(have < declared);
            let mut parser = StreamParser::new();
            let mut s = format!("blob\nmark :1\ndata {declared}\n").into_bytes();
            s.extend(std::iter::repeat_n(b'x', have));
            parser.push_data(&s);
            parser.finish();
            prop_assert!(parser.next_item().is_err());
        },
    )
    .check();
}

// ── InlineVec ─────────────────────────────────────────────────────

#[derive(Clone, Debug)]
enum VecOp {
    Push(u8),
    Pop,
    Extend(Vec<u8>),
    Clear,
    Set(usize, u8),
}

fn vec_op() -> Gen<VecOp> {
    gens::one_of([
        gens::u8_range(0..=9).map(VecOp::Push),
        gens::constant(VecOp::Pop),
        gens::vec(gens::u8_range(0..=9), 0..=3).map(VecOp::Extend),
        gens::constant(VecOp::Clear),
        gens::tuple((gens::usize_range(0..=4), gens::u8_range(0..=9)))
            .map(|(i, v)| VecOp::Set(i, v)),
    ])
}

#[tear_pbt::test(runs = 300)]
fn inline_vec_behaves_like_a_bounded_vec() {
    property(gens::vec(vec_op(), 0..=20), |_cx, ops| {
        const CAP: usize = 4;
        let mut v: InlineVec<u8, CAP> = InlineVec::new();
        let mut want: Vec<u8> = Vec::new();
        for op in ops {
            match op {
                VecOp::Push(x) => {
                    let r = v.push(x);
                    if want.len() < CAP {
                        prop_assert_eq!(r, Ok(()));
                        want.push(x);
                    } else {
                        // Overflow hands the element back untouched.
                        prop_assert_eq!(r, Err(x));
                    }
                }
                VecOp::Pop => prop_assert_eq!(v.pop(), want.pop()),
                VecOp::Extend(xs) => {
                    let r = v.extend_from_slice(&xs);
                    if want.len() + xs.len() <= CAP {
                        prop_assert_eq!(r, Ok(()));
                        want.extend_from_slice(&xs);
                    } else {
                        // All or nothing.
                        prop_assert_eq!(r, Err(CapacityError));
                    }
                }
                VecOp::Clear => {
                    v.clear();
                    want.clear();
                }
                VecOp::Set(i, x) => {
                    if i < want.len() {
                        v[i] = x;
                        want[i] = x;
                    }
                }
            }
            prop_assert_eq!(v.as_slice(), want.as_slice());
            prop_assert_eq!(v.is_empty(), want.is_empty());
        }
        // Iteration from both ends meets in the middle.
        let mut it = v.clone().into_iter();
        let mut front = Vec::new();
        let mut back = Vec::new();
        while let Some(x) = it.next() {
            front.push(x);
            if let Some(x) = it.next_back() {
                back.push(x);
            }
        }
        back.reverse();
        front.extend(back);
        prop_assert_eq!(front, want.clone());
        prop_assert_eq!(
            InlineVec::<u8, CAP>::from_slice(&want).map(|v| v.as_slice().to_vec()),
            Ok(want.clone())
        );
    })
    .check();
}

#[tear_pbt::test]
fn inline_vec_refuses_a_slice_past_its_capacity() {
    property(gens::vec(gens::u8_range(0..=9), 3..=8), |_cx, xs| {
        prop_assert_eq!(InlineVec::<u8, 2>::from_slice(&xs), Err(CapacityError));
        prop_assert_eq!(InlineVec::<u8, 2>::capacity(), 2);
    })
    .check();
}
