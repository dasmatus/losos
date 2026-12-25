//! One file a commit writes: its path, its new bytes and the message.

use super::words::Words;
use crate::paths::CommitId;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// `bytes` of `None` takes `path` away.
#[derive(losos_fields::Fields)]
#[fields(get(bytes, message), build)]
pub struct FileChange<'a> {
    path: &'a str,
    bytes: Option<&'a [u8]>,
    message: &'a str,
}

impl FileChange<'_> {
    /// Fills a scratch index from `parent`, or leaves it empty for a first
    /// commit.
    #[must_use]
    pub fn read_args(parent: Option<&str>) -> Vec<String> {
        Words::of(&["read-tree", parent.unwrap_or("--empty")])
    }

    /// Puts the written `blob` into the index at the path.
    #[must_use]
    pub fn stage_args(&self, blob: &str) -> Vec<String> {
        let entry = format!("100644,{blob},{}", self.path);
        Words::of(&["update-index", "--add", "--cacheinfo", &entry])
    }

    /// The line that takes the path out of the index. `--force-remove`
    /// wants a work tree, which a bare repository lacks; a zero mode on
    /// stdin drops the entry all the same.
    #[must_use]
    pub fn drop_line(&self) -> String {
        format!("0 {}\t{}\n", CommitId::none(), self.path)
    }
}

#[cfg(test)]
mod tests;
