//! Hashing one file the stat cache could not vouch for.

use super::*;
use speedrun_core::chunk::chunk_data;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use std::fs;
use std::os::unix::ffi::OsStrExt;

pub(crate) struct Processed {
    pub(crate) rel: String,
    pub(crate) mode: u32,
    pub(crate) blob: ObjectId,
    pub(crate) stat: StatEntry,
    pub(crate) objects: Vec<(ObjectId, Object)>,
}

/// A file the stat cache could not vouch for, carrying the stat
/// the scan already took so the hashing worker does not stat the
/// same file twice more (once for the link check, once in stat_of).
pub(crate) struct Pending {
    pub(crate) entry: WalkEntry,
    pub(crate) pre: Option<(u64, i128, u32, bool)>,
}

pub(crate) fn process_entry(pending: &Pending) -> std::result::Result<Processed, String> {
    let entry = &pending.entry;
    let (is_link, pre_stat) = match pending.pre {
        Some((_, _, _, link)) => (link, pending.pre),
        None => {
            let md = fs::symlink_metadata(&entry.abs).map_err(|e| format!("{}: {e}", entry.rel))?;
            let link = md.file_type().is_symlink();
            (
                link,
                stat_of(&md, link).ok().map(|(s, m, mo)| (s, m, mo, link)),
            )
        }
    };
    let data: Vec<u8> = if is_link {
        fs::read_link(&entry.abs)
            .map_err(|e| format!("{}: {e}", entry.rel))?
            .as_os_str()
            .as_bytes()
            .to_vec()
    } else {
        fs::read(&entry.abs).map_err(|e| format!("{}: {e}", entry.rel))?
    };
    let (size, mtime_ns, mode) = match pre_stat {
        Some((size, mtime_ns, mode, _)) => (size, mtime_ns, mode),
        None => {
            let md = fs::symlink_metadata(&entry.abs).map_err(|e| e.to_string())?;
            stat_of(&md, is_link).map_err(|e| e.to_string())?
        }
    };
    let chunks = chunk_data(&data);
    let mut objects: Vec<(ObjectId, Object)> = Vec::with_capacity(chunks.len() + 1);
    let mut ids = Vec::with_capacity(chunks.len());
    for (id, bytes) in chunks {
        objects.push((id, Object::Chunk(bytes)));
        ids.push(id);
    }
    let blob_obj = Object::Blob(ids);
    let blob = blob_obj.id();
    objects.push((blob, blob_obj));
    Ok(Processed {
        rel: entry.rel.clone(),
        mode,
        blob,
        stat: StatEntry {
            size,
            mtime_ns,
            mode,
            blob,
        },
        objects,
    })
}
