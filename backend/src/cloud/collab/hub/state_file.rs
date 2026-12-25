//! Writing a room's state beside its file.

use super::{atomic_write, Hub};
use losos_cloud_core::collab::DocKey;
use std::io;

impl Hub {
    pub(super) fn write_state(
        &self,
        key: &DocKey,
        state: &[u8],
        file: Option<(&[u8], &str)>,
    ) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        atomic_write(&self.path(key, "ydoc"), state)?;
        if let Some((base, etag)) = file {
            atomic_write(&self.path(key, "base"), base)?;
            atomic_write(&self.path(key, "etag"), etag.as_bytes())?;
        }
        Ok(())
    }
}
