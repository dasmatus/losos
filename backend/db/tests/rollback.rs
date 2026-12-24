//! A box that goes back to an older build, which opens the files with
//! SQLite, and then forward again.

use losos_db::{Connection, Open};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

struct Rollback {
    folder: tempfile::TempDir,
}

impl Rollback {
    fn new() -> Self {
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

    fn file(&self) -> PathBuf {
        self.folder.path().join("box.db")
    }

    fn turso(path: &Path) -> Connection {
        let open = Open::new().shared().wait(Duration::from_secs(10));
        open.carry(path).unwrap();
        let tables = open.at(path).unwrap();
        tables.pragma_update("journal_mode", "WAL").unwrap();
        tables
    }

    fn write(tables: &Connection, from: i64, many: i64) {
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
    fn older_build(path: &Path, from: i64, close: bool) {
        Self::build("write_with_sqlite", path, from, close);
    }

    /// The new build in a process of its own, the same way.
    fn new_build(path: &Path, from: i64, close: bool) {
        Self::build("write_with_turso", path, from, close);
    }

    fn build(which: &str, path: &Path, from: i64, close: bool) {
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
    fn told() -> (PathBuf, i64, bool) {
        let told = |name: &str| std::env::var(name).unwrap();
        let (from, close) = (told("LOSOS_DB_FROM"), told("LOSOS_DB_CLOSE"));
        let file = PathBuf::from(told("LOSOS_DB_FILE"));
        (file, from.parse().unwrap(), close == "true")
    }

    /// Stopped by a signal with the file open, so nothing is tidied up.
    fn killed() {
        let own = std::process::id().to_string();
        Command::new("kill").args(["-KILL", &own]).status().unwrap();
    }

    fn count(tables: &Connection) -> i64 {
        tables
            .query_row("SELECT count(*) FROM notes", [], |row| row.get(0))
            .unwrap()
    }
}

fn back_and_forth(checkpoint: &str) {
    let rollback = Rollback::new();
    let path = rollback.file();
    let tables = Rollback::turso(&path);
    Rollback::write(&tables, 1, 100);
    if !checkpoint.is_empty() {
        let mode = format!("PRAGMA wal_checkpoint({checkpoint})");
        tables.query_row(&mode, [], |_| Ok(())).unwrap();
    }
    drop(tables);
    Rollback::older_build(&path, 1000, false);
    let tables = Rollback::turso(&path);
    assert_eq!(Rollback::count(&tables), 140, "{checkpoint}");
}

#[test]
fn rows_of_an_older_build_survive_with_no_checkpoint() {
    back_and_forth("");
}

#[test]
fn rows_of_an_older_build_survive_a_passive_checkpoint() {
    back_and_forth("PASSIVE");
}

#[test]
fn rows_of_an_older_build_survive_a_restarted_log() {
    back_and_forth("RESTART");
}

#[test]
fn rows_of_an_older_build_survive_an_emptied_log() {
    back_and_forth("TRUNCATE");
}

/// Several rounds, stopped cleanly and not, and SQLite finds no damage.
#[test]
fn a_box_may_go_back_and_forth_many_times() {
    let rollback = Rollback::new();
    let path = rollback.file();
    let mut expected = 0;
    for round in 0..12 {
        let tables = Rollback::turso(&path);
        assert_eq!(Rollback::count(&tables), expected, "round {round}");
        Rollback::write(&tables, round * 1000 + 1, 30);
        if round % 3 == 0 {
            tables
                .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
                .unwrap();
        }
        drop(tables);
        let from = round * 1000 + 500;
        Rollback::older_build(&path, from, round % 2 == 1);
        expected += 70;
    }
    let tables = Rollback::turso(&path);
    assert_eq!(Rollback::count(&tables), expected);
    tables.check(&path).unwrap();
}

/// Both builds are killed with rows still in their logs, in turn.
#[test]
fn rows_survive_when_both_builds_are_killed() {
    let rollback = Rollback::new();
    let path = rollback.file();
    for round in 0..12 {
        Rollback::new_build(&path, round * 1000 + 1, round % 4 == 3);
        Rollback::older_build(&path, round * 1000 + 500, false);
        let tables = Rollback::turso(&path);
        assert_eq!(Rollback::count(&tables), (round + 1) * 80, "round {round}");
        tables.check(&path).unwrap();
    }
}

#[test]
#[ignore = "the older build in the tests above"]
fn write_with_sqlite() {
    let (file, from, close) = Rollback::told();
    let sqlite = rusqlite::Connection::open(file).unwrap();
    for id in from..from + 40 {
        sqlite
            .execute(
                "INSERT INTO notes (id, body) VALUES (?1, 'old build')",
                [id],
            )
            .unwrap();
    }
    if !close {
        Rollback::killed();
    }
}

#[test]
#[ignore = "the new build in the tests above"]
fn write_with_turso() {
    let (file, from, close) = Rollback::told();
    let tables = Rollback::turso(&file);
    Rollback::write(&tables, from, 40);
    if !close {
        Rollback::killed();
    }
}
