//! Three-way merges of trees, and merge bases.

use crate::fixtures::*;

use speedrun_core::store::MemoryStore;
use speedrun_core::sync::merge_base;
use tear_pbt::prelude::*;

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
