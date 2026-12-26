//! What a SQLite file says about itself in its first hundred bytes.

use crate::Result;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// The first bytes of a file.
pub(crate) struct Header([u8; 100]);

impl Header {
    /// Whether the file at `path` was made with `auto_vacuum`: then its
    /// header names a largest root page. A file not there yet was not.
    pub(crate) fn shrinks(path: &Path) -> Result<bool> {
        let Some(header) = Self::read(path)? else {
            return Ok(false);
        };
        Ok(header.0.get(52..56).is_some_and(|page| page != [0; 4]))
    }

    fn read(path: &Path) -> Result<Option<Self>> {
        let mut file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let mut header = Self([0; 100]);
        match file.read_exact(&mut header.0) {
            Ok(()) => Ok(Some(header)),
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}
