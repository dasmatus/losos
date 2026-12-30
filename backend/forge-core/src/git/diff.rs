//! What differs between two commits.

mod counts;
mod modes;
mod names;
mod patches;

use super::words::Words;
use alloc::string::String;
use alloc::vec::Vec;
use counts::Counts;
pub use modes::ModeChange;
use patches::Patches;

/// One file of a diff.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct FileDiff {
    path: String,
    /// Where a renamed or copied file came from.
    old_path: Option<String>,
    /// `added`, `modified`, `deleted`, `renamed`, `copied` or `changed`
    /// (its type, as a file turned link).
    status: &'static str,
    additions: i64,
    deletions: i64,
    binary: bool,
    /// The unified diff from the first `@@`, or `None` for a binary file and
    /// for one too large to show.
    patch: Option<String>,
    too_large: bool,
    /// Both sides hold the same bytes: only the name or the mode changed.
    same_content: bool,
    mode_change: Option<ModeChange>,
}

/// How much of a diff's patches a page is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchLimit {
    /// The most of one file's patch.
    File,
    /// The most of a whole diff's patches.
    Total,
}

impl PatchLimit {
    #[must_use]
    pub fn bytes(self) -> usize {
        match self {
            PatchLimit::File => 256 * 1024,
            PatchLimit::Total => 2 * 1024 * 1024,
        }
    }
}

/// The three looks at a diff that [`FileDiff::from_git`] puts together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffPart {
    /// Which files, and what happened to each.
    Names,
    /// Lines added and deleted.
    Counts,
    /// The patches.
    Patch,
}

impl DiffPart {
    /// Asks git for this part of the diff between two commits.
    #[must_use]
    pub fn args(self, from: &str, to: &str) -> Vec<String> {
        let mut args = Words::of(&["-c", "core.quotePath=false", "diff"]);
        args.extend(Words::of(match self {
            DiffPart::Names => &["--name-status", "-z"],
            DiffPart::Counts => &["--numstat", "-z"],
            DiffPart::Patch => &["--unified=3"],
        }));
        args.extend(Words::of(&[
            "--no-color",
            "--no-ext-diff",
            "--find-renames",
            "--full-index",
            from,
            to,
            "--",
        ]));
        args
    }
}

impl FileDiff {
    /// Every file that differs, with its patch, from git's three answers.
    /// One with the same content, name and mode as before is left out.
    #[must_use]
    pub fn from_git(names: &str, counts: &str, patch: &str) -> Vec<FileDiff> {
        let mut files = Self::parse_names(names);
        for (file, count) in files.iter_mut().zip(Counts::parse(counts)) {
            count.put(file);
        }
        Patches::split(patch).put(&mut files);
        files.retain(Self::changes_something);
        files
    }

    fn changes_something(&self) -> bool {
        !self.same_content || self.mode_change.is_some() || self.status != "modified"
    }
}

#[cfg(test)]
mod kinds_tests;
#[cfg(test)]
mod tests;
