//! What a SQLite file says about itself in its first hundred bytes.

use crate::{Open, Result};
use std::fs::File;
use std::os::unix::fs::FileExt as _;
use std::path::Path;

/// The first bytes of a file.
pub(crate) struct Header([u8; 100]);

impl Header {
    /// Whether the file was made with `auto_vacuum`: then its header names a
    /// largest root page.
    pub(crate) fn shrinks(tables: &File) -> Result<bool> {
        let Some(header) = Self::read(tables)? else {
            return Ok(false);
        };
        Ok(header.0.get(52..56).is_some_and(|page| page != [0; 4]))
    }

    fn read(tables: &File) -> Result<Option<Self>> {
        let mut header = Self([0; 100]);
        match tables.read_exact_at(&mut header.0, 0) {
            Ok(()) => Ok(Some(header)),
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

impl Open {
    /// Whether the file at `path` was made with `auto_vacuum`. The engine
    /// reads such a file, and [`Open::at`] refuses to write to it.
    ///
    /// # Errors
    /// The file cannot be read.
    pub fn shrinks(path: &Path) -> Result<bool> {
        Header::shrinks(&File::open(path)?)
    }
}
