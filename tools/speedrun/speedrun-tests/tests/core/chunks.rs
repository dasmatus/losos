//! Chunking, blobs and object ids.

use crate::fixtures::*;
use std::collections::BTreeSet;

use speedrun_core::chunk::{chunk_data, chunk_id, Chunker};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use speedrun_core::store::{blob_bytes, blob_from_data, MemoryStore};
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
