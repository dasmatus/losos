//! Both builds of a service on one file, each in a process of its own.

use losos_db::{Connection, Open};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub(crate) struct Rollback {
    folder: tempfile::TempDir,
}

impl Rollback {
    pub(crate) fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let sqlite = rusqlite::Connection::open(folder.path().join("box.db")).unwrap();
        sqlite
            .execute_batch(
                "PRAGMA journal_mode = WAL;
                 CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT);",
            )
            .unwrap();
        Self { folder }
    }

    pub(crate) fn file(&self) -> PathBuf {
        self.folder.path().join("box.db")
    }

    pub(crate) fn turso(path: &Path) -> Connection {
        let open = Open::new().shared().wait(Duration::from_secs(10));
        open.carry(path).unwrap();
        let tables = open.at(path).unwrap();
        tables.pragma_update("journal_mode", "WAL").unwrap();
        tables
    }

    pub(crate) fn write(tables: &Connection, from: i64, many: i64) {
        for id in from..from + many {
            tables
                .execute(
                    "INSERT INTO notes (id, body) VALUES (?1, 'new build')",
                    [id],
                )
                .unwrap();
        }
    }

    /// The older build, a process of its own, writes 40 rows. It is killed
    /// with the file open, unless it is to close it.
    pub(crate) fn older_build(path: &Path, from: i64, close: bool) {
        Self::build("write_with_sqlite", path, from, close);
    }

    /// The new build in a process of its own, the same way.
    pub(crate) fn new_build(path: &Path, from: i64, close: bool) {
        Self::build("write_with_turso", path, from, close);
    }

    pub(crate) fn build(which: &str, path: &Path, from: i64, close: bool) {
        let done = Command::new(std::env::current_exe().unwrap())
            .args([which, "--ignored", "--exact"])
            .env("LOSOS_DB_FILE", path)
            .env("LOSOS_DB_FROM", from.to_string())
            .env("LOSOS_DB_CLOSE", close.to_string())
            .status()
            .unwrap();
        assert_eq!(done.success(), close);
    }

    /// What the test told this process: the file, the first row, and
    /// whether to close the file.
    pub(crate) fn told() -> (PathBuf, i64, bool) {
        let told = |name: &str| std::env::var(name).unwrap();
        let (from, close) = (told("LOSOS_DB_FROM"), told("LOSOS_DB_CLOSE"));
        let file = PathBuf::from(told("LOSOS_DB_FILE"));
        (file, from.parse().unwrap(), close == "true")
    }

    /// Stopped by a signal with the file open, so nothing is tidied up.
    pub(crate) fn killed() {
        let own = std::process::id().to_string();
        Command::new("kill").args(["-KILL", &own]).status().unwrap();
    }

    pub(crate) fn count(tables: &Connection) -> i64 {
        tables
            .query_row("SELECT count(*) FROM notes", [], |row| row.get(0))
            .unwrap()
    }
}
