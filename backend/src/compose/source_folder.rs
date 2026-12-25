//! The folder an app came in, read from the disk.

use super::{AppFolder, Tree};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// The folder of files an app ships, which only root writes.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct SourceFolder<'a>(&'a Path);

impl AppFolder for SourceFolder<'_> {
    type Error = std::io::Error;

    fn read(&self, path: &str) -> std::io::Result<Vec<u8>> {
        std::fs::read(self.0.join(path))
    }

    fn walk(&self) -> std::io::Result<Vec<String>> {
        Tree::walk(self.0)
    }

    fn runs(&self, path: &str) -> std::io::Result<bool> {
        let meta = std::fs::metadata(self.0.join(path))?;
        Ok(meta.permissions().mode() & 0o100 != 0)
    }
}

#[cfg(test)]
mod tests;
