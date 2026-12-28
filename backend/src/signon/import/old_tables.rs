//! An older build's file of tables, read without changing a byte of it: a
//! copy is taken into a folder of its own, folded with the log a power cut
//! may have left beside the file, and only the copy is opened.

use anyhow::Context;
use losos_db::{Connection, Copied, Open};
use std::ops::Deref;
use std::path::Path;
use std::time::Duration;
use tempfile::TempDir;

/// The copy, gone again when dropped.
pub(super) struct OldTables {
    conn: Connection,
    folder: TempDir,
}

impl OldTables {
    /// Copy the file at `path` and open the copy.
    ///
    /// # Errors
    /// When the file is missing, cannot be read, or is no database.
    pub(super) fn open(path: &Path) -> anyhow::Result<OldTables> {
        if !path.exists() {
            anyhow::bail!("there is no {}", path.display());
        }
        let folder = tempfile::tempdir().context("a folder for the copy")?;
        let copy = folder.path().join("tables");
        let copied = Open::new().wait(Duration::from_secs(5)).copy(path, &copy);
        if let Copied::Unread(why) =
            copied.with_context(|| format!("copying {}", path.display()))?
        {
            // What the import needs may still be whole; if not, it fails.
            tracing::warn!(?path, why, "this file is damaged");
        }
        Ok(OldTables {
            conn: Connection::open(&copy).with_context(|| format!("opening {}", path.display()))?,
            folder,
        })
    }

    /// The open copy, and the folder that must outlive it.
    pub(super) fn into_parts(self) -> (Connection, TempDir) {
        (self.conn, self.folder)
    }
}

impl Deref for OldTables {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.conn
    }
}
