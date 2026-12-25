//! Files of tables as a build that used SQLite left them, for the tests of
//! the services that take them over.

use std::path::{Path, PathBuf};

pub(crate) struct OlderTables;

impl OlderTables {
    /// Write `script` to a file called `name` in `folder` and leave it as a
    /// power cut does: the newest rows are only in the log beside it.
    pub(crate) fn leave(folder: &Path, name: &str, script: &str) -> PathBuf {
        let (live, left) = (folder.join("live"), folder.join(name));
        let sqlite = rusqlite::Connection::open(&live).unwrap();
        sqlite
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;")
            .unwrap();
        sqlite.execute_batch(script).unwrap();
        std::fs::copy(&live, &left).unwrap();
        std::fs::copy(folder.join("live-wal"), Self::beside(&left, "-wal")).unwrap();
        left
    }

    pub(crate) fn beside(file: &Path, ending: &str) -> PathBuf {
        let mut name = file.as_os_str().to_owned();
        name.push(ending);
        name.into()
    }
}
