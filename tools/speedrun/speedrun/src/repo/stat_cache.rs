//! The per-workspace stat cache: which files are known not to have changed.

use crate::error::Result;
use speedrun_core::hash::ObjectId;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct StatEntry {
    pub(crate) size: u64,
    pub(crate) mtime_ns: i128,
    pub(crate) mode: u32,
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

/// How close to the cache's writing an mtime makes an entry racy:
/// file timestamps come from a coarse clock, and some filesystems
/// keep whole or even two seconds.
pub(crate) const RACY_NS: i128 = 2_000_000_000;

/// The stat cache file: `SRSTAT1\n`, the time it was written as i128
/// LE, a byte saying whether a tree id follows, the id, then per entry (sorted by path) the path's length
/// as u32 LE, the path, size u64, mtime i128, mode u32 and the blob
/// id. Binary, because parsing a text line per file was a third of a
/// no-op status on a tree of a few thousand files.
pub(crate) const STAT_MAGIC: &[u8] = b"SRSTAT1\n";

pub(crate) fn load_stat_cache(path: &Path) -> StatCache {
    let Ok(bytes) = fs::read(path) else {
        return StatCache::default();
    };
    match bytes.strip_prefix(STAT_MAGIC) {
        Some(body) => parse_stat_cache(body).unwrap_or_default(),
        // An older speedrun's text file: read once, rewritten binary.
        None => parse_stat_text(&String::from_utf8_lossy(&bytes)),
    }
}

pub(crate) fn parse_stat_cache(body: &[u8]) -> Option<StatCache> {
    fn take<'a>(b: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        let (head, rest) = (b.get(..n)?, b.get(n..)?);
        *b = rest;
        Some(head)
    }
    fn id(b: &mut &[u8]) -> Option<ObjectId> {
        Some(ObjectId(take(b, 32)?.try_into().ok()?))
    }
    let mut b = body;
    let written_ns = i128::from_le_bytes(take(&mut b, 16)?.try_into().ok()?);
    let tree = match take(&mut b, 1)?[0] {
        0 => None,
        _ => Some(id(&mut b)?),
    };
    let mut entries = Vec::new();
    while !b.is_empty() {
        let len = u32::from_le_bytes(take(&mut b, 4)?.try_into().ok()?) as usize;
        let rel = String::from_utf8(take(&mut b, len)?.to_vec()).ok()?;
        let size = u64::from_le_bytes(take(&mut b, 8)?.try_into().ok()?);
        let mtime_ns = i128::from_le_bytes(take(&mut b, 16)?.try_into().ok()?);
        let mode = u32::from_le_bytes(take(&mut b, 4)?.try_into().ok()?);
        let blob = id(&mut b)?;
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

pub(crate) fn parse_stat_text(text: &str) -> StatCache {
    let mut out = StatCache::default();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != 5 {
            continue;
        }
        let (Ok(size), Ok(mtime), Ok(mode), Ok(blob)) = (
            f[1].parse::<u64>(),
            f[2].parse::<i128>(),
            u32::from_str_radix(f[3], 8),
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

pub(crate) fn save_stat_cache(
    path: &Path,
    entries: &BTreeMap<String, StatEntry>,
    tree: Option<ObjectId>,
) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let size: usize = entries.keys().map(|k| k.len() + 96).sum();
    let mut out = Vec::with_capacity(STAT_MAGIC.len() + 33 + size);
    out.extend_from_slice(STAT_MAGIC);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as i128)
        .unwrap_or(0);
    out.extend_from_slice(&now.to_le_bytes());
    match tree {
        Some(t) => {
            out.push(1);
            out.extend_from_slice(&t.0);
        }
        None => out.push(0),
    }
    for (p, e) in entries {
        out.extend_from_slice(&(p.len() as u32).to_le_bytes());
        out.extend_from_slice(p.as_bytes());
        out.extend_from_slice(&e.size.to_le_bytes());
        out.extend_from_slice(&e.mtime_ns.to_le_bytes());
        out.extend_from_slice(&e.mode.to_le_bytes());
        out.extend_from_slice(&e.blob.0);
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, out)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
