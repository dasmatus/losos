//! A sign-in service's SQLite file, opened by this root daemon: never made
//! when missing, and any journal file opened here handed back to the
//! file's owner, since the service runs as its own user and could not
//! write past a root-owned one.

use std::path::{Component, Path, PathBuf};

/// The file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqliteFile {
    path: PathBuf,
}

impl SqliteFile {
    const TRUSTED_BASE_DIR: &'static str = "/var/lib/losos-login";
    const DEFAULT_DB_PATH: &'static str = "/var/lib/losos-login/sessions.sqlite3";

    fn sanitize_sqlite_path(path: PathBuf) -> PathBuf {
        let trusted_base = Path::new(Self::TRUSTED_BASE_DIR);
        if path.is_absolute()
            && path.starts_with(trusted_base)
            && path
                .components()
                .all(|c| !matches!(c, Component::ParentDir | Component::CurDir))
        {
            return path;
        }
        tracing::warn!(
            path = ?path,
            "rejecting untrusted sqlite path; falling back to default login store path"
        );
        PathBuf::from(Self::DEFAULT_DB_PATH)
    }

    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> SqliteFile {
        SqliteFile {
            path: Self::sanitize_sqlite_path(path.into()),
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A connection, read-only unless `write`; none when the service has
    /// not made its file yet.
    #[must_use]
    pub fn open(&self, write: bool) -> Option<rusqlite::Connection> {
        use rusqlite::OpenFlags;
        if !self.path.exists() {
            return None;
        }
        let flags = if write {
            OpenFlags::SQLITE_OPEN_READ_WRITE
        } else {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        };
        match rusqlite::Connection::open_with_flags(
            &self.path,
            flags | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        ) {
            Ok(conn) => {
                let _ = conn.busy_timeout(std::time::Duration::from_secs(2));
                Some(conn)
            }
            Err(e) => {
                tracing::warn!(error = ?e, "could not open LosOS Login's database");
                None
            }
        }
    }

    /// Hand any journal file beside the database back to its owner.
    pub fn give_back(&self) {
        use std::os::unix::fs::MetadataExt;
        let Ok(meta) = std::fs::metadata(&self.path) else {
            return;
        };
        for suffix in ["-journal", "-wal", "-shm"] {
            let mut side = self.path.clone().into_os_string();
            side.push(suffix);
            let side = PathBuf::from(side);
            let theirs = std::fs::metadata(&side)
                .is_ok_and(|m| m.uid() == meta.uid() && m.gid() == meta.gid());
            if side.exists() && !theirs {
                if let Err(e) = std::os::unix::fs::chown(&side, Some(meta.uid()), Some(meta.gid()))
                {
                    tracing::warn!(error = ?e, "could not hand a database journal back to LosOS Login");
                }
            }
        }
    }
}
