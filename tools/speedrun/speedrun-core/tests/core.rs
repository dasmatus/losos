use std::collections::{BTreeMap, BTreeSet};

use speedrun_core::check::{detect, RepoSignals};
use speedrun_core::chunk::chunk_data;
use speedrun_core::hash::ObjectId;
use speedrun_core::merge::{has_conflict_markers, merge_text_with_markers, merge_trees};
use speedrun_core::object::{Commit, Object, MODE_FILE};
use speedrun_core::store::{blob_bytes, blob_from_data, MemoryStore};
use speedrun_core::sync::{merge_base, plan_transfer, reachable};
use speedrun_core::tree::{build_tree, changed_paths, flatten_root, ChangeKind, FileMap};
use speedrun_core::Store;

/// Deterministic byte source (LCG) so chunk-boundary tests are stable.
fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) as u8
        })
        .collect()
}

fn snapshot(store: &mut MemoryStore, files: &[(&str, &[u8])], parents: &[ObjectId]) -> ObjectId {
    let mut map = FileMap::new();
    for (path, data) in files {
        let id = blob_from_data(store, data).unwrap();
        map.insert(path.to_string(), (MODE_FILE, id));
    }
    let tree = build_tree(store, &map).unwrap();
    store
        .put(&Object::Commit(Commit {
            tree,
            parents: parents.to_vec(),
            message: "snap".into(),
            author: "test".into(),
            time: 1_700_000_000,
            git: None,
        }))
        .unwrap()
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

#[test]
fn chunking_resynchronises_after_an_insertion() {
    let base = noise(256 * 1024, 42);
    let mut edited = b"a one-line insertion at the very front\n".to_vec();
    edited.extend_from_slice(&base);

    let base_ids: BTreeSet<ObjectId> = chunk_data(&base).into_iter().map(|(id, _)| id).collect();
    let edited_chunks = chunk_data(&edited);
    let shared = edited_chunks
        .iter()
        .filter(|(id, _)| base_ids.contains(id))
        .count();
    // Average chunk is 4 KiB; the insertion can only disturb the
    // first few chunks before the gear hash resyncs. Anything under
    // 90% shared would mean boundaries are positional, not content.
    let ratio = shared as f64 / edited_chunks.len() as f64;
    assert!(
        ratio > 0.9,
        "only {:.0}% of chunks survived an insertion",
        ratio * 100.0
    );
}

#[test]
fn blob_roundtrip_and_empty_file() {
    let mut store = MemoryStore::new();
    let data = noise(100_000, 7);
    let id = blob_from_data(&mut store, &data).unwrap();
    assert_eq!(blob_bytes(&mut store, &id).unwrap(), data);

    let empty = blob_from_data(&mut store, b"").unwrap();
    assert_eq!(blob_bytes(&mut store, &empty).unwrap(), Vec::<u8>::new());
}

#[test]
fn tree_build_flatten_and_changed_paths() {
    let mut store = MemoryStore::new();
    let v1 = snapshot(
        &mut store,
        &[
            ("a/b/c.txt", b"one"),
            ("a/top.txt", b"top"),
            ("z.txt", b"zed"),
        ],
        &[],
    );
    let v2 = snapshot(
        &mut store,
        &[
            ("a/b/c.txt", b"one changed"),
            ("a/top.txt", b"top"),
            ("new.txt", b"new"),
        ],
        &[v1],
    );

    let (v1_tree, v2_tree) = (tree_of(&mut store, v1), tree_of(&mut store, v2));
    let flat = flatten_root(&mut store, &v2_tree).unwrap();
    assert_eq!(flat.len(), 3);
    assert!(flat.contains_key("a/b/c.txt"));

    let changes = changed_paths(&mut store, Some(v1_tree), Some(v2_tree)).unwrap();
    let got: Vec<(&str, ChangeKind)> = changes
        .iter()
        .map(|c| (c.path.as_str(), c.kind.clone()))
        .collect();
    assert_eq!(
        got,
        [
            ("a/b/c.txt", ChangeKind::Modified),
            ("new.txt", ChangeKind::Added),
            ("z.txt", ChangeKind::Deleted),
        ]
    );
}

#[test]
fn merge_takes_disjoint_edits_and_flags_the_same_line() {
    let mut store = MemoryStore::new();
    let base_text = b"l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\n";
    let base = snapshot(&mut store, &[("f.txt", base_text)], &[]);

    // Disjoint line edits merge, at chunk or line granularity.
    let ours = snapshot(
        &mut store,
        &[("f.txt", b"L1 ours\nl2\nl3\nl4\nl5\nl6\nl7\nl8\n")],
        &[base],
    );
    let theirs = snapshot(
        &mut store,
        &[("f.txt", b"l1\nl2\nl3\nl4\nl5\nl6\nl7\nL8 theirs\n")],
        &[base],
    );
    let out = merge3(&mut store, base, ours, theirs);
    assert!(out.conflicts.is_empty(), "conflicts: {:?}", out.conflicts);
    let merged = flatten_root(&mut store, &out.tree).unwrap();
    let bytes = blob_bytes(&mut store, &merged["f.txt"].1).unwrap();
    assert_eq!(bytes, b"L1 ours\nl2\nl3\nl4\nl5\nl6\nl7\nL8 theirs\n");

    // Identical edits merge too (taken once, not a conflict).
    let same = snapshot(
        &mut store,
        &[("f.txt", b"l1\nSAME\nl3\nl4\nl5\nl6\nl7\nl8\n")],
        &[base],
    );
    let out = merge3(&mut store, base, same, same);
    assert!(out.conflicts.is_empty());

    // Both sides rewriting the same line differently is a conflict,
    // reported by path, with ours surviving in the tree.
    let c1 = snapshot(
        &mut store,
        &[("f.txt", b"l1\nOURS\nl3\nl4\nl5\nl6\nl7\nl8\n")],
        &[base],
    );
    let c2 = snapshot(
        &mut store,
        &[("f.txt", b"l1\nTHEIRS\nl3\nl4\nl5\nl6\nl7\nl8\n")],
        &[base],
    );
    let out = merge3(&mut store, base, c1, c2);
    assert_eq!(out.conflicts.len(), 1);
    assert_eq!(out.conflicts[0].path, "f.txt");
    let merged = flatten_root(&mut store, &out.tree).unwrap();
    let bytes = blob_bytes(&mut store, &merged["f.txt"].1).unwrap();
    assert!(bytes.windows(4).any(|w| w == b"OURS"));
}

#[test]
fn merge_delete_versus_modify_is_a_conflict() {
    let mut store = MemoryStore::new();
    let base = snapshot(&mut store, &[("keep.txt", b"k"), ("gone.txt", b"v1")], &[]);
    let ours = snapshot(&mut store, &[("keep.txt", b"k")], &[base]);
    let theirs = snapshot(
        &mut store,
        &[("keep.txt", b"k"), ("gone.txt", b"v2")],
        &[base],
    );
    let out = merge3(&mut store, base, ours, theirs);
    assert_eq!(out.conflicts.len(), 1);
    assert_eq!(out.conflicts[0].path, "gone.txt");
    // The modified side survives so no work is lost silently.
    let merged = flatten_root(&mut store, &out.tree).unwrap();
    assert!(merged.contains_key("gone.txt"));
}

#[test]
fn sync_plan_sends_only_missing_chunks() {
    let mut store = MemoryStore::new();
    let big = noise(512 * 1024, 99);
    let v1 = snapshot(&mut store, &[("big.bin", &big), ("small.txt", b"s\n")], &[]);
    let remote_have = reachable(&mut store, v1).unwrap();

    // One line inserted at the front of the big file.
    let mut edited = b"inserted line\n".to_vec();
    edited.extend_from_slice(&big);
    let v2 = snapshot(
        &mut store,
        &[("big.bin", &edited), ("small.txt", b"s\n")],
        &[v1],
    );

    let plan = plan_transfer(&mut store, v2, &remote_have).unwrap();
    // New snapshot + root tree + new blob + disturbed chunks only.
    // Copying the file would be ~130 chunks; the plan must be a
    // small handful.
    assert!(
        plan.len() <= 10,
        "plan has {} objects for a one-line edit: {plan:?}",
        plan.len()
    );
    let total = reachable(&mut store, v2).unwrap().len();
    assert!(total > 100, "fixture too small to prove anything: {total}");
}

#[test]
fn merge_base_of_forked_snapshots() {
    let mut store = MemoryStore::new();
    let root = snapshot(&mut store, &[("a.txt", b"1")], &[]);
    let left = snapshot(&mut store, &[("a.txt", b"left")], &[root]);
    let right = snapshot(&mut store, &[("a.txt", b"right")], &[root]);
    let right2 = snapshot(&mut store, &[("a.txt", b"right2")], &[right]);
    assert_eq!(merge_base(&mut store, left, right2).unwrap(), Some(root));
    assert_eq!(merge_base(&mut store, root, right2).unwrap(), Some(root));
}

#[test]
fn check_detection_follows_the_changed_files() {
    let mut signals = RepoSignals {
        manifests: [
            "Cargo.toml".into(),
            "pyproject.toml".into(),
            "package.json".into(),
        ]
        .into_iter()
        .collect(),
        scripts: ["pytest", "ruff", "test", "lint"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        package_manager: Some("npm".into()),
        has_tests: true,
        make_targets: BTreeSet::new(),
        ..RepoSignals::default()
    };
    signals.manifests.insert("go.mod".into());

    let ids = |changed: &[&str]| -> Vec<String> {
        detect(
            &signals,
            &changed.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        )
        .iter()
        .map(|j| j.id.clone())
        .collect()
    };

    assert_eq!(
        ids(&["src/main.rs"]),
        ["rust-test", "rust-clippy", "rust-fmt"]
    );
    assert_eq!(ids(&["app/x.py"]), ["python-pytest", "python-ruff"]);
    assert_eq!(ids(&["web/a.ts"]), ["js-test", "js-lint"]);
    assert_eq!(ids(&["main.go"]), ["go-test", "go-vet"]);
    assert_eq!(ids(&["notes.md"]), Vec::<String>::new());
    assert_eq!(ids(&[]), Vec::<String>::new());

    // A JS change with a typecheck script and bun picks bun up.
    signals.package_manager = Some("bun".into());
    signals.scripts.insert("typecheck".into());
    let jobs = detect(&signals, &["web/a.ts".to_string()]);
    assert!(jobs
        .iter()
        .any(|j| j.id == "js-typecheck" && j.program == "bun"));
}

#[test]
fn object_ids_roundtrip_hex_and_prefix() {
    let id = ObjectId::from_bytes(b"speedrun");
    assert_eq!(ObjectId::from_hex(&id.to_hex()).unwrap(), id);
    assert!(id.starts_with_hex(&id.to_hex()[..8]));
    assert!(!id.starts_with_hex("zz"));
    // Same bytes, different kind: different address.
    let chunk = Object::Chunk(b"x".to_vec()).id();
    let blob = Object::Blob(vec![chunk]).id();
    assert_ne!(chunk, blob);
}

#[test]
fn filemap_fixture_keeps_tree_entries_sorted() {
    // build_tree must sort entries by name even when the flat map's
    // byte order disagrees ('-' sorts before '/').
    let mut store = MemoryStore::new();
    let mut files: FileMap = BTreeMap::new();
    for (path, data) in [
        ("a-b.txt", &b"dash"[..]),
        ("a/x.txt", b"nested"),
        ("a.txt", b"plain"),
    ] {
        let id = blob_from_data(&mut store, data).unwrap();
        files.insert(path.to_string(), (MODE_FILE, id));
    }
    let root = build_tree(&mut store, &files).unwrap();
    let flat = flatten_root(&mut store, &root).unwrap();
    assert_eq!(
        flat.keys().collect::<Vec<_>>(),
        files.keys().collect::<Vec<_>>()
    );
}

#[test]
fn check_detection_scopes_jobs_per_package_in_a_monorepo() {
    let signals = RepoSignals {
        manifests: [
            "backend/Cargo.toml".into(),
            "tools/x/Cargo.toml".into(),
            "Cargo.toml".into(),
        ]
        .into_iter()
        .collect(),
        ..RepoSignals::default()
    };
    let jobs = detect(
        &signals,
        &[
            "backend/src/lib.rs".to_string(),
            "tools/x/src/lib.rs".to_string(),
            "README.md".to_string(),
        ],
    );
    let cwds: Vec<(String, Option<String>)> =
        jobs.iter().map(|j| (j.id.clone(), j.cwd.clone())).collect();
    assert_eq!(
        cwds,
        [
            ("rust-test:backend".into(), Some("backend".into())),
            ("rust-clippy:backend".into(), Some("backend".into())),
            ("rust-fmt:backend".into(), Some("backend".into())),
            ("rust-test:tools/x".into(), Some("tools/x".into())),
            ("rust-clippy:tools/x".into(), Some("tools/x".into())),
            ("rust-fmt:tools/x".into(), Some("tools/x".into())),
        ]
    );
    // A root-level Rust change runs at the root only.
    let jobs = detect(&signals, &["src/lib.rs".to_string()]);
    assert!(jobs.iter().all(|j| j.cwd.is_none()) && jobs.len() == 3);
}

#[test]
fn fast_export_stream_parses_blobs_commits_and_merges() {
    use speedrun_core::gitstream::{parse, ExportItem, GitChange};
    let stream = b"blob\nmark :1\ndata 6\nhello\n\ncommit refs/heads/main\nmark :2\nauthor A U Thor <a@x> 1700000000 +0000\ncommitter A U Thor <a@x> 1700000000 +0000\ndata 4\nmsg\n\nM 100644 :1 dir/f.txt\n\ncommit refs/heads/main\nmark :3\nauthor A U Thor <a@x> 1700000100 +0000\ncommitter A U Thor <a@x> 1700000100 +0000\ndata 3\nm2\nfrom :2\nmerge :2\nD dir/f.txt\n\n";
    let items = parse(stream).unwrap();
    assert_eq!(items.len(), 3);
    match &items[0] {
        ExportItem::Blob { mark, data } => {
            assert_eq!(*mark, 1);
            assert_eq!(data, b"hello\n");
        }
        other => panic!("{other:?}"),
    }
    match &items[1] {
        ExportItem::Commit {
            changes, author, ..
        } => {
            assert_eq!(author.as_ref().unwrap().time, 1_700_000_000);
            assert_eq!(
                changes,
                &[GitChange::Modify {
                    mode: 0o100644,
                    blob_mark: 1,
                    path: "dir/f.txt".into()
                }]
            );
        }
        other => panic!("{other:?}"),
    }
    match &items[2] {
        ExportItem::Commit {
            from,
            merges,
            changes,
            ..
        } => {
            assert_eq!(*from, Some(2));
            assert_eq!(merges, &[2]);
            assert_eq!(changes.len(), 1);
        }
        other => panic!("{other:?}"),
    }
    // C-style quoting round-trips through our quoter.
    use speedrun_core::gitstream::{quote_path, unquote_path};
    assert_eq!(unquote_path(&quote_path("sp ace/é.txt")), "sp ace/é.txt");
}

#[test]
fn tree_objects_pure_ids_match_the_stored_build() {
    use speedrun_core::tree::{root_tree_id, tree_objects};
    let mut store = MemoryStore::new();
    let mut files: FileMap = BTreeMap::new();
    for (path, data) in [
        ("a/b/c.txt", &b"one"[..]),
        ("a/top.txt", b"top"),
        ("z/last.txt", b"last"),
        ("root.txt", b"root"),
    ] {
        let id = blob_from_data(&mut store, data).unwrap();
        files.insert(path.to_string(), (MODE_FILE, id));
    }
    let (pure_root, objects) = tree_objects(&files).unwrap();
    assert_eq!(root_tree_id(&files).unwrap(), pure_root);
    let stored_root = build_tree(&mut store, &files).unwrap();
    assert_eq!(
        pure_root, stored_root,
        "pure ids must match the stored build"
    );
    // Inserting the pure objects into a fresh store rebuilds the
    // same root (the fast path's contract).
    let mut fresh = MemoryStore::new();
    let mut last = pure_root;
    for (id, obj) in &objects {
        last = fresh.put(obj).unwrap();
        assert_eq!(last, *id);
    }
    assert_eq!(last, pure_root);
    assert_eq!(flatten_root(&mut fresh, &pure_root).unwrap().len(), 4);
}

#[test]
fn changed_paths_reports_mode_only_changes_with_new_mode() {
    use speedrun_core::object::MODE_EXEC;
    let mut store = MemoryStore::new();
    let blob = blob_from_data(&mut store, b"run me\n").unwrap();
    let mut plain = FileMap::new();
    plain.insert("run.sh".into(), (MODE_FILE, blob));
    let mut exec = FileMap::new();
    exec.insert("run.sh".into(), (MODE_EXEC, blob));
    let t1 = build_tree(&mut store, &plain).unwrap();
    let t2 = build_tree(&mut store, &exec).unwrap();
    let changes = changed_paths(&mut store, Some(t1), Some(t2)).unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].kind, ChangeKind::Modified);
    assert_eq!(changes[0].new_mode, Some(MODE_EXEC));
    assert_eq!(changes[0].new, Some(blob));
}

#[test]
fn chunk_id_matches_chunk_data() {
    use speedrun_core::chunk::{chunk_data, chunk_id};
    let data: Vec<u8> = (0..100_000u32)
        .map(|i| (i.wrapping_mul(2654435761) >> 24) as u8)
        .collect();
    for (id, bytes) in chunk_data(&data) {
        assert_eq!(id, chunk_id(&bytes));
    }
    assert_eq!(
        chunk_id(b""),
        speedrun_core::object::Object::Chunk(Vec::new()).id()
    );
}

#[test]
fn glob_matching_table() {
    use speedrun_core::glob::{glob_match, matches_ignore};
    assert!(glob_match("result", "result"));
    assert!(!glob_match("result", "results"));
    assert!(glob_match("*.log", "build.log"));
    assert!(!glob_match("*.log", "build.txt"));
    assert!(glob_match("a?c", "abc"));
    assert!(!glob_match("a?c", "ac"));
    assert!(glob_match("**/target", "x/y/target"));
    assert!(glob_match("*", ""));
    assert!(glob_match("a*c*e", "abcde"));

    assert!(matches_ignore(
        "node_modules",
        "a/node_modules/pkg/index.js"
    ));
    assert!(!matches_ignore("node_modules", "a/node_modulesx"));
    assert!(matches_ignore("/root-only.txt", "root-only.txt"));
    assert!(!matches_ignore("/root-only.txt", "sub/root-only.txt"));
    assert!(matches_ignore("build/", "build/out.bin"));
    assert!(matches_ignore("foo/bar", "foo/bar/baz.txt"));
    assert!(!matches_ignore("# comment", "anything"));
    assert!(!matches_ignore("", "anything"));
}

#[test]
fn apply_changes_matches_full_rebuilds() {
    use speedrun_core::tree::apply_changes;
    let mut store = MemoryStore::new();
    let blob = |store: &mut MemoryStore, data: &[u8]| blob_from_data(store, data).unwrap();
    let mut files: FileMap = BTreeMap::new();
    for (path, data) in [
        ("a/b/c.txt", &b"one"[..]),
        ("a/top.txt", b"top"),
        ("solo.txt", b"solo"),
    ] {
        let id = blob(&mut store, data);
        files.insert(path.into(), (MODE_FILE, id));
    }
    let base = build_tree(&mut store, &files).unwrap();

    // Modify one leaf, add a nested file, delete a subtree leaf.
    let new_blob = blob(&mut store, b"two");
    let added = blob(&mut store, b"added");
    let root = apply_changes(
        &mut store,
        Some(base),
        &[
            ("a/b/c.txt".into(), Some((MODE_FILE, new_blob))),
            ("a/b/deep/new.txt".into(), Some((MODE_FILE, added))),
            ("solo.txt".into(), None),
        ],
    )
    .unwrap();
    let mut expected = files.clone();
    expected.insert("a/b/c.txt".into(), (MODE_FILE, new_blob));
    expected.insert("a/b/deep/new.txt".into(), (MODE_FILE, added));
    expected.remove("solo.txt");
    assert_eq!(root, build_tree(&mut store, &expected).unwrap());

    // File -> directory and back, emptying a directory away.
    let root2 = apply_changes(
        &mut store,
        Some(root),
        &[
            ("a/top.txt".into(), None),
            ("a/top.txt/inside.txt".into(), Some((MODE_FILE, added))),
        ],
    )
    .unwrap();
    let mut expected2 = expected.clone();
    expected2.remove("a/top.txt");
    expected2.insert("a/top.txt/inside.txt".into(), (MODE_FILE, added));
    assert_eq!(root2, build_tree(&mut store, &expected2).unwrap());

    // No-op changes keep the same root (no gratuitous new trees).
    let same = apply_changes(
        &mut store,
        Some(root2),
        &[("a/top.txt/inside.txt".into(), Some((MODE_FILE, added)))],
    )
    .unwrap();
    assert_eq!(same, root2);
}

#[test]
fn streaming_blob_matches_in_memory_blob() {
    use speedrun_core::chunk::Chunker;
    let mut store = MemoryStore::new();
    for len in [0usize, 1, 1023, 1024, 4096, 70_000, 300_000] {
        let data: Vec<u8> = (0..len as u32)
            .map(|i| ((i.wrapping_mul(2654435761)) >> 24) as u8)
            .collect();
        let expect = blob_from_data(&mut store, &data).unwrap();
        // Feed the chunker in awkward 7-byte slices: boundaries
        // must land exactly where the whole-slice chunker puts them.
        let mut chunker = Chunker::new();
        let mut ids = Vec::new();
        for piece in data.chunks(7) {
            ids.extend(chunker.feed(piece, |bytes| store.put_chunk(bytes)).unwrap());
        }
        ids.extend(chunker.finish(|bytes| store.put_chunk(bytes)).unwrap());
        let got = store.put(&Object::Blob(ids)).unwrap();
        assert_eq!(got, expect, "len {len}");
    }
}

#[test]
fn fast_export_parses_gitlinks_and_inline_blobs() {
    use speedrun_core::gitstream::{parse, ExportItem, GitChange};
    let sha = "00112233445566778899aabbccddeeff00112233";
    let stream = format!(
        "commit refs/heads/main\nmark :1\nauthor A <a@x> 1700000000 +0000\ncommitter A <a@x> 1700000000 +0000\ndata 2\nm\nM 160000 {sha} sub\nM 100644 inline hello.txt\ndata 3\nhi\n\n"
    );
    let items = parse(stream.as_bytes()).unwrap();
    match &items[0] {
        ExportItem::Commit { changes, .. } => {
            assert_eq!(changes.len(), 2);
            match &changes[0] {
                GitChange::Gitlink { sha: got, path } => {
                    assert_eq!(path, "sub");
                    assert_eq!(got[0], 0x00);
                    assert_eq!(got[1], 0x11);
                    assert_eq!(got[19], 0x33);
                }
                other => panic!("{other:?}"),
            }
            match &changes[1] {
                GitChange::Inline { mode, path, data } => {
                    assert_eq!(*mode, 0o100644);
                    assert_eq!(path, "hello.txt");
                    assert_eq!(data, b"hi\n");
                }
                other => panic!("{other:?}"),
            }
        }
        other => panic!("{other:?}"),
    }
    // The padded id round-trips the sha.
    let id = speedrun_core::ObjectId::gitlink_id(&[7u8; 20]);
    assert_eq!(id.as_gitlink(), Some([7u8; 20]));
    assert!(speedrun_core::ObjectId::from_bytes(b"x")
        .as_gitlink()
        .is_none());
}

#[test]
fn inline_vec_fixed_capacity_semantics() {
    use speedrun_core::smallvec::{CapacityError, InlineVec};
    let mut v: InlineVec<u8, 3> = InlineVec::new();
    assert!(v.is_empty());
    assert_eq!(InlineVec::<u8, 3>::capacity(), 3);
    v.push(1).unwrap();
    v.push(2).unwrap();
    assert_eq!(v.as_slice(), &[1, 2]);
    assert_eq!(&v[1], &2);
    v[1] = 9;
    assert_eq!(v.as_slice(), &[1, 9]);

    // Overflow hands the element back, contents untouched.
    v.push(3).unwrap();
    assert_eq!(v.push(4), Err(4));
    assert_eq!(v.as_slice(), &[1, 9, 3]);

    // extend_from_slice is all-or-nothing.
    assert_eq!(v.extend_from_slice(&[7]), Err(CapacityError));
    assert_eq!(v.as_slice(), &[1, 9, 3]);
    v.clear();
    v.extend_from_slice(&[5, 6, 7]).unwrap();
    assert_eq!(v.as_slice(), &[5, 6, 7]);
    assert_eq!(
        InlineVec::<u8, 2>::from_slice(&[1, 2, 3]),
        Err(CapacityError)
    );

    // pop + double-ended iteration order.
    let mut it = InlineVec::<u32, 4>::from_slice(&[10, 20, 30])
        .unwrap()
        .into_iter();
    assert_eq!(it.next(), Some(10));
    assert_eq!(it.next_back(), Some(30));
    assert_eq!(it.next(), Some(20));
    assert_eq!(it.next(), None);

    // Deref to slice: the chunker-shaped use (bounded byte buffer).
    let mut buf: InlineVec<u8, 16> = InlineVec::new();
    buf.extend_from_slice(b"hello").unwrap();
    assert_eq!(&buf[..], b"hello");
    assert_eq!(buf.pop(), Some(b'o'));
}

#[test]
fn streaming_parser_matches_whole_slice_parse() {
    use speedrun_core::gitstream::{parse, StreamParser};
    let sha = "00112233445566778899aabbccddeeff00112233";
    let stream = format!(
        "blob\nmark :1\ndata 6\nhello\n\ncommit refs/heads/main\nmark :2\nauthor A <a@x> 1700000000 +0000\ncommitter A <a@x> 1700000000 +0000\ndata 4\nmsg\n\nM 100644 :1 dir/f.txt\nM 160000 {sha} sub\n\nblob\nmark :3\ndata 3\nxyz"
    );
    let expect = parse(stream.as_bytes()).unwrap();
    let mut parser = StreamParser::new();
    let mut got = Vec::new();
    for piece in stream.as_bytes().chunks(7) {
        parser.push_data(piece);
        while let Some(item) = parser.next_item().unwrap() {
            got.push(item);
        }
    }
    parser.finish();
    while let Some(item) = parser.next_item().unwrap() {
        got.push(item);
    }
    assert_eq!(got, expect);
    // Truncated at true EOF is corrupt, not incomplete-forever.
    let mut truncated = StreamParser::new();
    truncated.push_data(b"blob\nmark :1\ndata 10\nshort");
    truncated.finish();
    assert!(truncated.next_item().is_err());
}

#[test]
fn streaming_parser_handles_line_aligned_feeds() {
    use speedrun_core::gitstream::StreamParser;
    let mut parser = StreamParser::new();
    let mut got = Vec::new();
    // Feed exactly on line boundaries: each push ends right where
    // the parser needs the next line (the pos==len edge).
    for piece in [
        b"blob\n".as_slice(),
        b"mark :1\n",
        b"data 6\n",
        b"hello\n",
        b"\n",
    ] {
        parser.push_data(piece);
        while let Some(item) = parser.next_item().unwrap() {
            got.push(item);
        }
    }
    parser.finish();
    while let Some(item) = parser.next_item().unwrap() {
        got.push(item);
    }
    assert_eq!(got.len(), 1);
    match &got[0] {
        speedrun_core::gitstream::ExportItem::Blob { mark, data } => {
            assert_eq!(*mark, 1);
            assert_eq!(data, b"hello\n");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn conflict_markers_wrap_only_the_overlapping_lines() {
    let base = b"l1\nl2\nl3\nl4\nl5\n";
    let ours = b"L1 ours\nl2\nOURS\nl4\nl5\n";
    let theirs = b"l1\nl2\nTHEIRS\nl4\nL5 theirs\n";
    let text = merge_text_with_markers(base, ours, theirs, "main", "feat").unwrap();
    assert_eq!(
        text,
        b"L1 ours\nl2\n<<<<<<< main\nOURS\n=======\nTHEIRS\n>>>>>>> feat\nl4\nL5 theirs\n"
    );
    assert!(has_conflict_markers(&text));
    assert!(!has_conflict_markers(ours));

    // An edit on one side that spans two of the other's joins them
    // into one block, each side shown over the whole run.
    let ours = b"l1\nX\nl3\nY\nl5\n";
    let theirs = b"l1\nZ\n";
    let text = merge_text_with_markers(base, ours, theirs, "a", "b").unwrap();
    assert_eq!(
        text,
        b"l1\n<<<<<<< a\nX\nl3\nY\nl5\n=======\nZ\n>>>>>>> b\n"
    );

    // A last line without a newline still leaves the markers on
    // lines of their own.
    let text = merge_text_with_markers(b"a", b"b", b"c", "o", "t").unwrap();
    assert_eq!(text, b"<<<<<<< o\nb\n=======\nc\n>>>>>>> t\n");

    // Binary content is left to the caller.
    assert!(merge_text_with_markers(b"\0a", b"\0b", b"\0c", "o", "t").is_none());
}
