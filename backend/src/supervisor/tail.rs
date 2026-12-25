//! The last lines of a rebuild's log.

use losos_unit_watch::Tail;
use std::path::Path;

/// The last lines of a rebuild's log.
pub struct LogTail;

impl LogTail {
    /// Last non-empty line of `lines`, trimmed and capped.
    #[must_use]
    pub fn last_log_line(lines: &[String]) -> String {
        Tail::last_line(lines)
    }

    /// Last non-empty line of the log at `path`, reading only its end.
    #[must_use]
    pub fn log_tail(path: &Path) -> String {
        Tail::of_file(path)
    }
}
