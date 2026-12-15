//! Files replaced whole, so a reader never sees half of one.

use std::fs;
use std::path::Path;

use crate::error::Result;

/// Write through a temporary file beside the target, then rename.
pub(super) trait WriteAtomically {
    fn write_atomically(&self, bytes: &[u8]) -> Result<()>;
}

impl WriteAtomically for Path {
    fn write_atomically(&self, bytes: &[u8]) -> Result<()> {
        if let Some(parent) = self.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = self.with_extension(format!("tmp{}", std::process::id()));
        fs::write(&tmp, bytes)?;
        fs::rename(&tmp, self)?;
        Ok(())
    }
}
