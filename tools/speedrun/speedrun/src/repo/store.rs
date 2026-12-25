//! The file-per-object store and the set of objects it knows it holds.

use super::ObjectBucket;
use speedrun_core::hash::ObjectId;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The ids known to be stored: an immutable `base` shared by worker stores
/// plus this one's own writes. `buckets` marks which of the 256 fanout dirs
/// were read; a dir is read when an id in it is first asked about, so a
/// small snapshot never lists the whole store.
#[derive(losos_fields::Fields)]
#[fields(copy(buckets))]
pub(crate) struct PresentSet {
    base: Option<Arc<HashSet<ObjectId>>>,
    own: HashSet<ObjectId>,
    buckets: [bool; 256],
    /// Lookups answered by a stat in each bucket not read yet: a
    /// bucket is read once it has had a few, so a snapshot's handful
    /// of objects costs a stat each and an import still lists each
    /// fanout dir once.
    stats: [u8; 256],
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

#[derive(losos_fields::Fields)]
#[fields(
    get(objects_dir, common, tmp_token, tmp_seq, pid, present, reads),
    copy(dirs_seen),
    set(reads),
    edit(tmp_seq, reads)
)]
pub(crate) struct FsStore {
    objects_dir: PathBuf,
    common: PathBuf,
    /// Fanout subdirs already created by this process (256 possible).
    dirs_seen: [bool; 256],
    /// Per-instance random tmp token: tmp names must not collide
    /// across processes sharing a store (mesh filesystems, pid reuse).
    tmp_token: u64,
    tmp_seq: u64,
    /// Cached at construction: `process::id()` is a syscall, and
    /// tmp naming runs it once per published object.
    pid: u32,
    /// The present-set, trusted for this process once seeded: `has` and puts
    /// use it instead of a stat. `None` means never seeded. Another process
    /// deleting objects meanwhile is not seen; reads never consult it.
    present: Option<PresentSet>,
    /// The ids read while a command records them for its hint.
    reads: Option<Vec<ObjectId>>,
}

// Opening a store and knowing which objects it holds.
impl FsStore {
    pub(crate) fn new(common: &Path) -> FsStore {
        FsStore {
            objects_dir: common.join("objects"),
            common: common.to_path_buf(),
            dirs_seen: [false; 256],
            tmp_token: FsStore::fresh_token(),
            tmp_seq: 0,
            pid: std::process::id(),
            present: None,
            reads: None,
        }
    }

    /// A store whose objects dir is known empty (a just-initialised
    /// clone destination): seeds the present-set without a scan.
    pub(crate) fn new_known_empty(common: &Path) -> FsStore {
        let mut store = FsStore::new(common);
        store.present = Some(PresentSet::seeded(HashSet::new()));
        store
    }

    /// A store seeded from a snapshot the caller already scanned
    /// (sync planning): workers share the `Arc` instead of each
    /// rescanning the destination.
    pub(crate) fn with_shared_present(common: &Path, present: Arc<HashSet<ObjectId>>) -> FsStore {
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
        let bucket = usize::from(id.bytes()[0]);
        let p = self.present.get_or_insert_with(PresentSet::lazy);
        if p.buckets[bucket] || p.own.contains(id) {
            return p.contains(id);
        }
        if p.stats[bucket] < BucketStats::BeforeScan as u8 {
            p.stats[bucket] += 1;
            let there = self.path_for(id).exists();
            if there {
                self.insert_present(*id);
            }
            return there;
        }
        let mut found = HashSet::new();
        self.objects_dir.scan_bucket(id.bytes()[0], &mut found);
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
    pub(crate) fn note_removed(&mut self, id: ObjectId) {
        if let Some(p) = &mut self.present {
            if p.base.is_some() {
                let base = p.base.take().unwrap();
                p.own.extend(base.iter().copied());
            }
            p.own.remove(&id);
        }
    }

    pub(crate) fn scan_objects(&self) -> BTreeSet<ObjectId> {
        self.scan_set().into_iter().collect()
    }

    /// The scan behind `scan_objects`, collecting straight into the
    /// set the present-cache seeds from (no `BTree` round trip).
    fn scan_set(&self) -> HashSet<ObjectId> {
        let mut out = HashSet::new();
        for bucket in 0..=255u8 {
            self.objects_dir.scan_bucket(bucket, &mut out);
        }
        out
    }
}

/// How many single stats a fanout dir answers before it is read whole.
#[derive(Clone, Copy)]
pub(crate) enum BucketStats {
    BeforeScan = 16,
}
