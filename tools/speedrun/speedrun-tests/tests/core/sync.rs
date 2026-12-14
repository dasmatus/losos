//! Sync planning: whole-history plans and tree deltas.

use crate::fixtures::*;
use std::collections::BTreeSet;

use speedrun_core::store::MemoryStore;
use speedrun_core::sync::{plan_delta, plan_transfer, reachable};
use tear_pbt::prelude::*;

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
