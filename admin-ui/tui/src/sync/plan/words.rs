//! What a step says of itself.

use super::Step;
use crate::tr;

impl Step {
    pub(in crate::sync) fn path(&self) -> &str {
        match self {
            Step::Agree(path)
            | Step::Forget(path)
            | Step::FolderHere(path)
            | Step::FolderThere(path)
            | Step::Download(path)
            | Step::Upload(path, _)
            | Step::Compare(path)
            | Step::DeleteHere(path)
            | Step::DeleteThere(path)
            | Step::FolderGoneHere(path)
            | Step::FolderGoneThere(path) => path,
        }
    }

    pub(in crate::sync) fn left(&self, why: &str) -> String {
        tr!("tui.sync.left", path = self.path(), why = why)
    }

    /// Whether the person would call it a change.
    pub(in crate::sync) fn counts(&self) -> bool {
        !matches!(self, Step::Agree(_) | Step::Forget(_))
    }
}
