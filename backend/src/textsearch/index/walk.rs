//! The owner's files as they stand now.

use std::path::Path;
use std::time::UNIX_EPOCH;

/// How a file looked: when it changed (nanoseconds) and its size.
pub(super) type Stamp = (i64, i64);

/// The walk over a folder and all below it.
pub(super) struct Walk;

impl Walk {
    /// Every file under `root` but half-finished uploads, with its stamp.
    pub(super) fn of(root: &Path) -> impl Iterator<Item = (String, Stamp)> + '_ {
        let entries = walkdir::WalkDir::new(root).follow_links(false).min_depth(1);
        entries.into_iter().filter_map(move |entry| {
            let entry = entry.ok().filter(|entry| entry.file_type().is_file())?;
            let path = entry.path().strip_prefix(root).ok()?.to_str()?.to_string();
            if path.rsplit_once('.').is_some_and(|(_, end)| end == "part") {
                return None;
            }
            let meta = entry.metadata().ok()?;
            let changed = meta.modified().ok()?.duration_since(UNIX_EPOCH);
            let changed = changed.map_or(0, |since| {
                i64::try_from(since.as_nanos()).unwrap_or(i64::MAX)
            });
            let size = i64::try_from(meta.len()).unwrap_or(i64::MAX);
            Some((path, (changed, size)))
        })
    }
}
