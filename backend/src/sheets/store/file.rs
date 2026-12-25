//! A workbook's file on disk. Every path to it goes through here, because
//! the engine wants each program to open a file the same way: a file an
//! older box made with SQLite is carried over once, with a copy kept.

use super::id_ok;
use losos_db::{Connection, Copied, Open};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(test)]
mod busy_tests;
#[cfg(test)]
mod tests;

/// How long a request waits for another one writing the same workbook.
enum Wait {
    Seconds = 5,
}

/// How large a workbook's log may grow before it is worked into the file.
enum Log {
    Bytes = 1024 * 1024,
}

/// Where one workbook is kept.
pub(crate) struct WorkbookFile {
    path: PathBuf,
}

impl WorkbookFile {
    /// The file of the workbook `id` in `root`, which may not exist yet.
    pub(crate) fn of(root: &Path, id: &str) -> Result<Self, String> {
        id_ok(id)?;
        Ok(Self {
            path: root.join(format!("{id}.db")),
        })
    }

    pub(super) fn exists(&self) -> bool {
        self.path.exists()
    }

    /// The backup and the command line open a workbook beside the service.
    fn way() -> Open {
        Open::new()
            .shared()
            .wait(Duration::from_secs(Wait::Seconds as u64))
    }

    /// Opens the workbook, and makes it when missing. A reader opens it to
    /// write as well: the engine keeps one state per file in a process, and
    /// a read-only one would refuse the edits of everybody else.
    pub(crate) fn open(&self) -> Result<Connection, String> {
        self.carry()?;
        Self::way().at(&self.path).map_err(|e| e.to_string())
    }

    /// Works a long log into the file. The engine does not do it for a
    /// connection that lives as long as one request, and every edit would
    /// take longer. When someone else is busy, the next request does it.
    pub(super) fn trim(&self, conn: &Connection) {
        let log = self.path.with_extension("db-wal");
        if fs::metadata(log).is_ok_and(|log| log.len() > Log::Bytes as u64) {
            drop(conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)"));
        }
    }

    /// Takes over a file an older box made. After the first time it does
    /// nothing.
    fn carry(&self) -> Result<(), String> {
        Self::way()
            .carry(&self.path)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// The workbook as it stands at one moment, while others may write it.
    pub(super) fn copy(&self) -> Result<Vec<u8>, String> {
        let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
        let copy = folder.path().join("workbook.db");
        match Self::way().copy(&self.path, &copy) {
            Ok(Copied::Whole) => {}
            // Every byte is there, but the engine cannot read it as tables.
            Ok(Copied::Unread(why)) => return Err(why),
            Err(why) => return Err(why.to_string()),
        }
        fs::read(copy).map_err(|e| e.to_string())
    }

    /// Writes an imported database as this new workbook, executing nothing
    /// in it. One the engine cannot open or copy leaves no file behind.
    pub(crate) fn install(self, bytes: &[u8]) -> Result<Self, String> {
        if bytes.get(..16) != Some(b"SQLite format 3\0") {
            return Err("workbook.db is not a SQLite database".to_string());
        }
        if self.exists() {
            return Err("that workbook exists already".to_string());
        }
        self.write(bytes)
            .and_then(|()| self.carry())
            .and_then(|()| self.copy().map(drop))
            .inspect_err(|_| self.forget())
            .map(|()| self)
    }

    /// Removes a workbook that did not come to be, and what lies beside it.
    pub(crate) fn forget(&self) {
        let (Some(root), Some(name)) = (self.path.parent(), self.path.file_name()) else {
            return;
        };
        let name = name.to_string_lossy();
        for entry in fs::read_dir(root).into_iter().flatten().flatten() {
            if entry.file_name().to_string_lossy().starts_with(&*name) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    /// The file gets its name once it is whole, so that nobody lists half
    /// of it.
    fn write(&self, bytes: &[u8]) -> Result<(), String> {
        if let Some(root) = self.path.parent() {
            fs::create_dir_all(root).map_err(|e| e.to_string())?;
        }
        let part = self.path.with_extension("db.part");
        fs::write(&part, bytes).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&part, fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        fs::rename(&part, &self.path).map_err(|e| e.to_string())
    }
}
