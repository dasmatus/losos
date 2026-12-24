//! Sync planning: whole-history plans and tree deltas.

use crate::fixtures::*;
use speedrun_core::prelude::*;
use std::collections::BTreeSet;

use speedrun_core::chunk::ChunkSize;
use speedrun_core::store::MemoryStore;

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
            let remote_have = store.reachable(v1).unwrap();

            let mut edited = big[..at].to_vec();
            edited.extend_from_slice(b"inserted line\n");
            edited.extend_from_slice(&big[at..]);
            let mut v2_files = one_file("big.bin", &edited);
            v2_files.insert("small.txt".into(), b"s\n".to_vec());
            let v2 = snapshot(&mut store, &v2_files, &[v1]);
            let plan = store.plan_transfer(v2, &remote_have).unwrap();
            // Snapshot, root tree, the new blob and the disturbed
            // chunks, and with what the remote holds that is all of v2.
            prop_assert!(plan.len() <= 10, "{} objects planned", plan.len());
            let mut remote = remote_have;
            remote.extend(plan);
            prop_assert_eq!(&remote, &store.reachable(v2).unwrap());
            // The whole file is many more: no chunk passes the maximum.
            let chunks = edited.chunk_data();
            prop_assert!(chunks.len() >= edited.len() / ChunkSize::Max.bytes());
            prop_assert!(chunks.iter().all(|(id, _)| remote.contains(id)));
        },
    )
    .example((99, 0))
    // Noise that cuts into few chunks: 91, where 116 is usual.
    .example((17_797_759_929_029_379_479, 0))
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
            let plan = store.plan_delta(head, base, 64).unwrap().unwrap();
            let want = store.reachable(head).unwrap();
            let mut remote = store.reachable(base).unwrap();
            // Nothing outside the head's history, and with what the
            // remote holds it is all of that history.
            prop_assert!(plan.iter().all(|id| want.contains(id)));
            remote.extend(plan.iter().copied());
            prop_assert!(want.is_subset(&remote));
            // Ids are listed once, and what plan_transfer would send is
            // all in it.
            let unique: BTreeSet<_> = plan.iter().copied().collect();
            prop_assert_eq!(unique.len(), plan.len());
            let at_base = store.reachable(base).unwrap();
            let full = store.plan_transfer(head, &at_base).unwrap();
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
        prop_assert!(store.plan_delta(merged, a, 64).unwrap().is_none());
        prop_assert!(store.plan_delta(b, other, 64).unwrap().is_none());
        prop_assert!(store.plan_delta(b, a, 0).unwrap().is_none());
        prop_assert_eq!(store.plan_delta(a, a, 0).unwrap(), Some(Vec::new()));
    })
    .check();
}
