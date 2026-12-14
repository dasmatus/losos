//! The file-per-object store and the set of objects it knows it holds.

use super::*;
use crate::error::Result;
use speedrun_core::hash::ObjectId;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A seeded present-set: an immutable snapshot `base` (shared when
/// several worker stores copy into one destination) plus this
/// instance's own insertions since seeding. `buckets` says which of
/// the 256 fanout dirs are known: a store reads one fanout dir the
/// first time an id in it is asked about, so a snapshot that writes a
/// handful of objects reads a handful of dirs instead of listing the
/// whole store (a 143k-object store took longer to list than git took
/// for the whole commit).
pub(crate) struct PresentSet {
    pub(crate) base: Option<Arc<HashSet<ObjectId>>>,
    pub(crate) own: HashSet<ObjectId>,
    pub(crate) buckets: [bool; 256],
    /// Lookups answered by a stat in each bucket not read yet: a
    /// bucket is read once it has had a few, so a snapshot's handful
    /// of objects costs a stat each and an import still lists each
    /// fanout dir once.
    pub(crate) stats: [u8; 256],
}

impl PresentSet {
    fn seeded(set: HashSet<ObjectId>) -> PresentSet {
        PresentSet {
            base: None,
            own: set,
            buckets: [true; 256],
            stats: [0; 256],
        }
    }

    fn lazy() -> PresentSet {
        PresentSet {
            base: None,
            own: HashSet::new(),
            buckets: [false; 256],
            stats: [0; 256],
        }
    }

    pub(crate) fn contains(&self, id: &ObjectId) -> bool {
        self.own.contains(id) || self.base.as_ref().is_some_and(|b| b.contains(id))
    }
}

pub struct FsStore {
    pub objects_dir: PathBuf,
    pub common: PathBuf,
    /// Fanout subdirs already created by this process (256 possible).
    pub(crate) dirs_seen: [bool; 256],
    /// Per-instance random tmp token: tmp names must not collide
    /// across processes sharing a store (mesh filesystems, pid reuse).
    pub(crate) tmp_token: u64,
    pub(crate) tmp_seq: u64,
    /// Cached at construction: `process::id()` is a syscall, and
    /// tmp naming runs it once per published object.
    pub(crate) pid: u32,
    /// In-process present-set, authoritative once seeded: `has` and
    /// the put paths consult it instead of statting the object path.
    /// Seeded lazily by a full scan on first use (an empty or not yet
    /// created objects dir seeds an empty set), then updated on
    /// every publish. `None` means never seeded: `copy_raw_to`'s
    /// destination check then falls back to a stat rather than
    /// forcing a scan per worker.
    ///
    /// The trust is process-lifetime only: another process writing
    /// or deleting objects in the same store after seeding is not
    /// seen (misses then rewrite identical bytes, harmless; hits
    /// could skip a needed write if the object was deleted). Reads
    /// (`get`/`get_shallow`) never consult it.
    pub(crate) present: Option<PresentSet>,
}

// Opening a store and knowing which objects it holds.
impl FsStore {
    pub fn new(common: &Path) -> FsStore {
        FsStore {
            objects_dir: common.join("objects"),
            common: common.to_path_buf(),
            dirs_seen: [false; 256],
            tmp_token: tmp_token(),
            tmp_seq: 0,
            pid: std::process::id(),
            present: None,
        }
    }

    /// A store whose objects dir is known empty (a just-initialised
    /// clone destination): seeds the present-set without a scan.
    pub fn new_known_empty(common: &Path) -> FsStore {
        let mut store = FsStore::new(common);
        store.present = Some(PresentSet::seeded(HashSet::new()));
        store
    }

    /// A store seeded from a snapshot the caller already scanned
    /// (sync planning): workers share the `Arc` instead of each
    /// rescanning the destination.
    pub fn with_shared_present(common: &Path, present: Arc<HashSet<ObjectId>>) -> FsStore {
        let mut store = FsStore::new(common);
        store.present = Some(PresentSet {
            base: Some(present),
            own: HashSet::new(),
            buckets: [true; 256],
            stats: [0; 256],
        });
        store
    }

    /// Is `id` stored? From the present-set where its fanout dir was
    /// read, else by a stat of its path, until that dir has answered
    /// enough stats to be worth reading whole.
    pub(crate) fn is_present(&mut self, id: &ObjectId) -> bool {
        const STATS_BEFORE_SCAN: u8 = 16;
        let bucket = id.0[0] as usize;
        let p = self.present.get_or_insert_with(PresentSet::lazy);
        if p.buckets[bucket] || p.own.contains(id) {
            return p.contains(id);
        }
        if p.stats[bucket] < STATS_BEFORE_SCAN {
            p.stats[bucket] += 1;
            let there = self.path_for(id).exists();
            if there {
                self.insert_present(*id);
            }
            return there;
        }
        let mut found = HashSet::new();
        scan_bucket(&self.objects_dir, bucket as u8, &mut found);
        let p = self.present.get_or_insert_with(PresentSet::lazy);
        p.own.extend(found);
        p.buckets[bucket] = true;
        p.contains(id)
    }

    pub(crate) fn insert_present(&mut self, id: ObjectId) {
        if let Some(p) = &mut self.present {
            p.own.insert(id);
        }
    }

    /// Record that `id` was deleted from this store by this process
    /// (gc): a shared base cannot be shrunk, so materialise it into
    /// `own` on first removal.
    pub fn note_removed(&mut self, id: ObjectId) {
        if let Some(p) = &mut self.present {
            if p.base.is_some() {
                let base = p.base.take().unwrap();
                p.own.extend(base.iter().copied());
            }
            p.own.remove(&id);
        }
    }

    pub fn scan_objects(&self) -> Result<BTreeSet<ObjectId>> {
        Ok(self.scan_set().into_iter().collect())
    }

    /// The scan behind `scan_objects`, collecting straight into the
    /// set the present-cache seeds from (no BTree round trip).
    fn scan_set(&self) -> HashSet<ObjectId> {
        let mut out = HashSet::new();
        for bucket in 0..=255u8 {
            scan_bucket(&self.objects_dir, bucket, &mut out);
        }
        out
    }
}
