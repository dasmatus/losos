//! Checking after a run that its inputs did not change under it.

use crate::prelude::*;
use std::fs;

use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;

use crate::repo::{Repo, StatEntry};

impl Repo {
    /// The file's blob id now, so a result is not stored under a key the tree
    /// moved away from during the run. An unchanged stat vouches for the
    /// snapshot's blob; only changed files are hashed again.
    pub(crate) fn current_blob(
        &self,
        rel: &str,
        expected: &ObjectId,
        stat: Option<&StatEntry>,
    ) -> Option<ObjectId> {
        let abs = self.root().join(rel);
        let md = fs::symlink_metadata(&abs).ok()?;
        let link = md.file_type().is_symlink();
        if let Some(st) = stat {
            if let Ok((size, mtime_ns, mode)) = md.stat_of(link) {
                if size == st.size() && mtime_ns == st.mtime_ns() && mode == st.mode() {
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
        let ids: Vec<ObjectId> = data
            .chunk_bounds()
            .iter()
            .map(|(a, b)| data[*a..*b].chunk_id())
            .collect();
        Some(Object::Blob(ids).id())
    }
}
