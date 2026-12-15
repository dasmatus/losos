//! The names a tree entry may carry. A tree from a peer is checked at
//! decode, so no checkout ever joins `..`, `a/b` or `.git` onto a path.

use super::TreeEntry;
use crate::error::{Error, Result};
use alloc::vec::Vec;

/// One path component, as a tree entry names it.
pub trait EntryName {
    /// Refuses the empty name, `.`, `..`, a slash, a NUL and `.git` in any case.
    /// # Errors
    /// Fails on a name a checkout could not write inside its folder.
    fn check_entry_name(&self) -> Result<()>;
}

impl EntryName for str {
    fn check_entry_name(&self) -> Result<()> {
        let bad = self.is_empty()
            || self == "."
            || self == ".."
            || self.bytes().any(|b| b == b'/' || b == 0)
            || self.eq_ignore_ascii_case(".git");
        if bad {
            return Err(Error::Corrupt("bad tree entry name"));
        }
        Ok(())
    }
}

/// A whole tree's entries.
pub trait EntryNames {
    /// Every name valid and none twice.
    /// # Errors
    /// Fails on a bad name or a name that repeats.
    fn check_entry_names(&self) -> Result<()>;
}

impl EntryNames for [TreeEntry] {
    fn check_entry_names(&self) -> Result<()> {
        for entry in self {
            entry.name.check_entry_name()?;
        }
        if self.windows(2).all(|w| w[0].name < w[1].name) {
            return Ok(());
        }
        let mut names: Vec<&str> = self.iter().map(|e| e.name.as_str()).collect();
        names.sort_unstable();
        if names.windows(2).any(|w| w[0] == w[1]) {
            return Err(Error::Corrupt("duplicate tree entry"));
        }
        Ok(())
    }
}
