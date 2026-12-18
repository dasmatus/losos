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
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> SqliteFile {
        SqliteFile { path: path.into() }
    }

    /// The path in the environment variable `name`, kept as `inside` keeps
    /// it; `fallback` when the variable is unset or empty.
    #[must_use]
    pub fn from_env(name: &str, fallback: &Path) -> SqliteFile {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map_or_else(
                || SqliteFile::new(fallback),
                |value| SqliteFile::inside(PathBuf::from(value), fallback),
            )
    }

    /// `path` when it lies inside `fallback`'s folder with no `.` or `..`
    /// in it, else `fallback`: the path comes from the unit's environment,
    /// and a root daemon opens and chowns what it names.
    #[must_use]
    pub fn inside(path: PathBuf, fallback: &Path) -> SqliteFile {
        let folder = fallback.parent().unwrap_or(fallback);
        let plain = path
            .components()
            .all(|part| !matches!(part, Component::ParentDir | Component::CurDir));
        if path.is_absolute() && plain && path.starts_with(folder) {
            return SqliteFile { path };
        }
        tracing::warn!(
            ?path,
            "LOSOS_LOGIN_STORE is outside LosOS Login's folder; using the default"
        );
        SqliteFile::new(fallback)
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

#[cfg(test)]
mod tests {
    use super::SqliteFile;
    use std::path::{Path, PathBuf};

    #[test]
    fn only_a_plain_path_inside_the_folder_is_kept() {
        let fallback = Path::new("/var/lib/losos-login/sessions.sqlite3");
        let kept = |path: &str| {
            SqliteFile::inside(PathBuf::from(path), fallback)
                .path()
                .to_owned()
        };
        assert_eq!(
            kept("/var/lib/losos-login/other.sqlite3"),
            Path::new("/var/lib/losos-login/other.sqlite3")
        );
        for refused in [
            "/etc/shadow",
            "/var/lib/losos-login/../x",
            "relative.sqlite3",
            "/var/lib/losos-login-evil/x",
        ] {
            assert_eq!(kept(refused), fallback, "{refused}");
        }
    }
}
