//! Text edits that turn one version of a file into another.
//!
//! When the file changes outside the editor (a sync app uploads it, or
//! `WebDAV` writes it), the document has to follow without throwing away what
//! the people in it are typing. So the new version arrives as a line diff,
//! and only the lines that changed are deleted and inserted
//! (`losos_cloud_core::collab::Edit`). The diff is made here, because its
//! time limit needs a clock.

use std::time::Duration;

pub use losos_cloud_core::collab::Edit;
use similar::TextDiff;

/// A diff of two large files gives up after this long and settles for a
/// coarser answer, which is still correct.
const TIMEOUT: Duration = Duration::from_millis(200);

/// The edits that make `old` read `new`, in ascending order. Apply them
/// last first, so each one's position is still valid.
pub(crate) fn edits(old: &str, new: &str) -> Vec<Edit> {
    Edit::of(&TextDiff::configure().timeout(TIMEOUT).diff_lines(old, new))
}
