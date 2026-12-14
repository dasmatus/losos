//! The per-workspace stat cache: which files are known not to have changed.

use super::byte_cursor::ByteCursor;
use crate::error::Result;
use crate::prelude::*;
use speedrun_core::hash::ObjectId;
use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct StatEntry {
    pub(crate) size: u64,
    pub(crate) mtime_ns: i128,
    pub(crate) mode: Mode,
    pub(crate) blob: ObjectId,
}

/// The stat cache: per path, the stat and blob of the last scan, and
/// the tree id of exactly that file set when a snapshot recorded it.
/// The tree lets a scan where every file hit skip rebuilding and
/// rehashing the whole tree, and its file set stands in for the head's
/// (no tree reads) when it equals the head's tree.
#[derive(Default)]
pub(crate) struct StatCache {
    pub(crate) tree: Option<ObjectId>,
    /// When the file was written (ns since the epoch). An entry whose
    /// mtime is this close to it is "racily clean" (git's term): the
    /// file could have changed again within the same timestamp tick
    /// after it was read, so its stat proves nothing and it is read
    /// again.
    pub(crate) written_ns: i128,
    pub(crate) entries: BTreeMap<String, StatEntry>,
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
                out.extend_from_slice(&t.0);
            }
            None => out.push(0),
        }
        for (p, e) in entries {
            out.extend_from_slice(&u32::try_from(p.len()).unwrap_or(u32::MAX).to_le_bytes());
            out.extend_from_slice(p.as_bytes());
            out.extend_from_slice(&e.size.to_le_bytes());
            out.extend_from_slice(&e.mtime_ns.to_le_bytes());
            out.extend_from_slice(&e.mode.bits().to_le_bytes());
            out.extend_from_slice(&e.blob.0);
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
            _ => Some(ObjectId(b.take_array::<32>()?)),
        };
        let mut entries = Vec::new();
        while !b.is_empty() {
            let len = u32::from_le_bytes(b.take_array::<4>()?) as usize;
            let rel = String::from_utf8(b.take_bytes(len)?.to_vec()).ok()?;
            let size = u64::from_le_bytes(b.take_array::<8>()?);
            let mtime_ns = i128::from_le_bytes(b.take_array::<16>()?);
            let mode = Mode::from_bits(u32::from_le_bytes(b.take_array::<4>()?)).ok()?;
            let blob = ObjectId(b.take_array::<32>()?);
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

impl StatCacheText for str {
    fn parse_stat_text(&self) -> StatCache {
        let mut out = StatCache::default();
        for line in self.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() != 5 {
                continue;
            }
            let (Ok(size), Ok(mtime), Ok(mode), Ok(blob)) = (
                f[1].parse::<u64>(),
                f[2].parse::<i128>(),
                u32::from_str_radix(f[3], 8)
                    .map_err(|_| ())
                    .and_then(|b| Mode::from_bits(b).map_err(|_| ())),
                ObjectId::from_hex(f[4]),
            ) else {
                continue;
            };
            out.entries.insert(
                f[0].to_string(),
                StatEntry {
                    size,
                    mtime_ns: mtime,
                    mode,
                    blob,
                },
            );
        }
        out
    }
}
