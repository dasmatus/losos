//! Checking after a run that its inputs did not change under it.

use std::fs;

use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;

use crate::repo::{Repo, StatEntry};

/// Verify a relevant file's current blob id (post-run TOCTOU
/// check: the job ran against the live tree, the key was computed
/// from the snapshot — if they diverged during the run, the result
/// must not be stored under the old key). Stat-first: an unchanged
/// stat against the snapshot's entry vouches for the blob without
/// re-reading or re-chunking the file; only stat-changed files are
/// re-hashed (from their bytes, discarding chunk payloads).
pub(crate) fn current_blob(
    repo: &Repo,
    rel: &str,
    expected: &ObjectId,
    stat: Option<&StatEntry>,
) -> Option<ObjectId> {
    let abs = repo.root.join(rel);
    let md = fs::symlink_metadata(&abs).ok()?;
    let link = md.file_type().is_symlink();
    if let Some(st) = stat {
        if let Ok((size, mtime_ns, mode)) = crate::repo::stat_of(&md, link) {
            if size == st.size && mtime_ns == st.mtime_ns && mode == st.mode {
                return Some(*expected);
            }
        }
    }
    let data = if link {
        fs::read_link(&abs)
            .ok()?
            .to_string_lossy()
            .into_owned()
            .into_bytes()
    } else if md.is_file() {
        fs::read(&abs).ok()?
    } else {
        return None;
    };
    let ids: Vec<ObjectId> = speedrun_core::chunk::chunk_bounds(&data)
        .iter()
        .map(|(a, b)| speedrun_core::chunk::chunk_id(&data[*a..*b]))
        .collect();
    Some(Object::Blob(ids).id())
}
