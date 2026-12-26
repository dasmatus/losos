//! Chunking, blobs and object ids.

use crate::fixtures::*;
use speedrun_core::prelude::*;
use std::collections::BTreeSet;

use speedrun_core::chunk::Chunker;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use speedrun_core::store::MemoryStore;
use speedrun_core::Store;
use tear_pbt::prelude::*;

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
                base.chunk_data().into_iter().map(|(id, _)| id).collect();
            let fresh = edited
                .chunk_data()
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

/// One long fixed input: a short one's chunk count varies too much from
/// seed to seed to pin the average.
#[test]
fn chunks_average_between_four_and_five_kib() {
    let data = noise(4 * 1024 * 1024, 99);
    let average = data.len() / data.chunk_bounds().len();
    assert!(
        (4096..=5120).contains(&average),
        "chunks average {average} bytes"
    );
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
            let id = store.blob_from_data(&data).unwrap();
            prop_assert_eq!(store.blob_bytes(&id).unwrap(), data);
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
            for (id, bytes) in (noise(len, seed)).chunk_data() {
                prop_assert_eq!(id, bytes.chunk_id());
            }
            prop_assert_eq!((b"").chunk_id(), Object::Chunk(Vec::new()).id());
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
            let expect = store.blob_from_data(&data).unwrap();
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
