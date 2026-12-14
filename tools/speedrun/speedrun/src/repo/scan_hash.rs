//! Hashing one file the stat cache could not vouch for.

use super::{Chunking, Mode, StatEntry, StatOf, WalkEntry};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

pub(crate) struct Processed {
    pub(crate) rel: String,
    pub(crate) mode: Mode,
    pub(crate) blob: ObjectId,
    pub(crate) stat: StatEntry,
    pub(crate) objects: Vec<(ObjectId, Object)>,
}

/// A file the stat cache could not vouch for, carrying the stat
/// the scan already took so the hashing worker does not stat the
/// same file twice more (once for the link check, once in `stat_of`).
pub(crate) struct Pending {
    pub(crate) abs: PathBuf,
    pub(crate) entry: WalkEntry,
    pub(crate) pre: Option<(u64, i128, Mode, bool)>,
}

impl Pending {
    pub(crate) fn process(&self) -> std::result::Result<Processed, String> {
        let entry = &self.entry;
        let (is_link, pre_stat) = if let Some((_, _, _, link)) = self.pre {
            (link, self.pre)
        } else {
            let md = fs::symlink_metadata(&self.abs).map_err(|e| format!("{}: {e}", entry.rel))?;
            let link = md.file_type().is_symlink();
            (
                link,
                md.stat_of(link).ok().map(|(s, m, mo)| (s, m, mo, link)),
            )
        };
        let data: Vec<u8> = if is_link {
            fs::read_link(&self.abs)
                .map_err(|e| format!("{}: {e}", entry.rel))?
                .as_os_str()
                .as_bytes()
                .to_vec()
        } else {
            fs::read(&self.abs).map_err(|e| format!("{}: {e}", entry.rel))?
        };
        let (size, mtime_ns, mode) = if let Some((size, mtime_ns, mode, _)) = pre_stat {
            (size, mtime_ns, mode)
        } else {
            let md = fs::symlink_metadata(&self.abs).map_err(|e| e.to_string())?;
            md.stat_of(is_link).map_err(|e| e.to_string())?
        };
        let chunks = data.chunk_data();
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
}
