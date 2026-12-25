//! The per-workspace stat cache: which files are known not to have changed.

mod as_text;

use super::byte_cursor::ByteCursor;
use crate::error::Result;
use crate::prelude::*;
use speedrun_core::hash::ObjectId;
use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(size, mtime_ns), copy(mode, blob), with(mode), build)]
pub(crate) struct StatEntry {
    size: u64,
    mtime_ns: i128,
    mode: Mode,
    blob: ObjectId,
}

/// The stat cache: per path, the stat and blob of the last scan, and
/// the tree id of exactly that file set when a snapshot recorded it.
/// The tree lets a scan where every file hit skip rebuilding and
/// rehashing the whole tree, and its file set stands in for the head's
/// (no tree reads) when it equals the head's tree.
#[derive(Default, losos_fields::Fields)]
#[fields(get(written_ns, entries), copy(tree), edit(entries), take(entries))]
pub(crate) struct StatCache {
    tree: Option<ObjectId>,
    /// When the file was written (ns since the epoch). An entry whose
    /// mtime is this close to it is "racily clean" (git's term): the
    /// file could have changed again within the same timestamp tick
    /// after it was read, so its stat proves nothing and it is read
    /// again.
    written_ns: i128,
    entries: BTreeMap<String, StatEntry>,
}

/// How close to the cache's writing an mtime makes an entry racy: file
/// timestamps come from a coarse clock, some filesystems keep two seconds.
#[derive(Clone, Copy)]
pub(crate) enum RacyWindow {
    Nanos = 2_000_000_000,
}

impl RacyWindow {
    pub(crate) fn nanos(self) -> i128 {
        self as i128
    }
}

/// The stat cache file: magic, write time (i128 LE), a tree-id flag and id,
/// then per path (sorted): length u32, path, size u64, mtime i128, mode
/// u32, blob id. Binary: a text line per file was a third of a no-op status.
#[derive(Clone, Copy)]
pub(crate) enum StatFormat {
    V1,
}

impl StatFormat {
    /// The bytes a cache file of this format starts with.
    pub(crate) fn magic(self) -> &'static [u8] {
        match self {
            Self::V1 => b"SRSTAT1\n",
        }
    }
}

pub(crate) trait StatCacheFile {
    fn load_stat_cache(&self) -> StatCache;

    fn save_stat_cache(
        &self,
        entries: &BTreeMap<String, StatEntry>,
        tree: Option<ObjectId>,
    ) -> Result<()>;
}

impl StatCacheFile for std::path::Path {
    fn load_stat_cache(&self) -> StatCache {
        let Ok(bytes) = fs::read(self) else {
            return StatCache::default();
        };
        match bytes.strip_prefix(StatFormat::V1.magic()) {
            Some(body) => body.parse_stat_cache().unwrap_or_default(),
            // An older speedrun's text file: read once, rewritten binary.
            None => (String::from_utf8_lossy(&bytes)).parse_stat_text(),
        }
    }

    fn save_stat_cache(
        &self,
        entries: &BTreeMap<String, StatEntry>,
        tree: Option<ObjectId>,
    ) -> Result<()> {
        if let Some(parent) = self.parent() {
            fs::create_dir_all(parent)?;
        }
        let size: usize = entries.keys().map(|k| k.len() + 96).sum();
        let mut out = Vec::with_capacity(StatFormat::V1.magic().len() + 33 + size);
        out.extend_from_slice(StatFormat::V1.magic());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos().cast_signed());
        out.extend_from_slice(&now.to_le_bytes());
        match tree {
            Some(t) => {
                out.push(1);
                out.extend_from_slice(&t.bytes());
            }
            None => out.push(0),
        }
        for (p, e) in entries {
            out.extend_from_slice(&u32::try_from(p.len()).unwrap_or(u32::MAX).to_le_bytes());
            out.extend_from_slice(p.as_bytes());
            out.extend_from_slice(&e.size.to_le_bytes());
            out.extend_from_slice(&e.mtime_ns.to_le_bytes());
            out.extend_from_slice(&e.mode.bits().to_le_bytes());
            out.extend_from_slice(&e.blob.bytes());
        }
        let tmp = self.with_extension("tmp");
        fs::write(&tmp, out)?;
        fs::rename(&tmp, self)?;
        Ok(())
    }
}

pub(crate) trait StatCacheBytes {
    fn parse_stat_cache(&self) -> Option<StatCache>;
}

impl StatCacheBytes for [u8] {
    fn parse_stat_cache(&self) -> Option<StatCache> {
        let mut b = self;
        let written_ns = i128::from_le_bytes(b.take_array::<16>()?);
        let tree = match b.take_array::<1>()?[0] {
            0 => None,
            _ => Some(ObjectId::new(b.take_array::<32>()?)),
        };
        let mut entries = Vec::new();
        while !b.is_empty() {
            let len = u32::from_le_bytes(b.take_array::<4>()?) as usize;
            let rel = String::from_utf8(b.take_bytes(len)?.to_vec()).ok()?;
            let size = u64::from_le_bytes(b.take_array::<8>()?);
            let mtime_ns = i128::from_le_bytes(b.take_array::<16>()?);
            let mode = Mode::from_bits(u32::from_le_bytes(b.take_array::<4>()?)).ok()?;
            let blob = ObjectId::new(b.take_array::<32>()?);
            entries.push((
                rel,
                StatEntry {
                    size,
                    mtime_ns,
                    mode,
                    blob,
                },
            ));
        }
        // Written sorted, so this is a bulk build; a file that is not
        // sorted still loads correctly, only slower.
        Some(StatCache {
            tree,
            written_ns,
            entries: entries.into_iter().collect(),
        })
    }
}

pub(crate) trait StatCacheText {
    fn parse_stat_text(&self) -> StatCache;
}
