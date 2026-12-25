//! What one program may do to a file it has open already, and what a reader
//! that comes first sees of the writers after it.

use losos_db::{Connection, Copied, Open};
use std::path::{Path, PathBuf};
use std::process::Command;

fn count(tables: &Connection) -> i64 {
    tables
        .query_row("SELECT count(*) FROM note", [], |row| row.get(0))
        .unwrap()
}

fn write(tables: &Connection, many: usize) {
    for _ in 0..many {
        tables
            .execute("INSERT INTO note VALUES ('a row of some length')", [])
            .unwrap();
    }
}

/// Run the test called `name` below as another program, on `file`.
fn another(name: &str, file: &Path) -> bool {
    Command::new(std::env::current_exe().unwrap())
        .args([name, "--ignored", "--exact"])
        .env("LOSOS_DB_FILE", file)
        .status()
        .unwrap()
        .success()
}

fn told() -> PathBuf {
    PathBuf::from(std::env::var("LOSOS_DB_FILE").unwrap())
}

#[test]
fn a_reader_that_comes_first_sees_later_writers() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("live.db");
    let tables = Open::new().shared().at(&file).unwrap();
    tables
        .execute_batch("CREATE TABLE note (body TEXT)")
        .unwrap();
    write(&tables, 300);
    drop(tables);
    let reader = Open::new().shared().read_only().at(&file).unwrap();
    assert_eq!(count(&reader), 300);
    assert!(another("empty_the_log_and_write", &file));
    assert_eq!(count(&reader), 800);
    reader.check(&file).unwrap();
    let copy = folder.path().join("copy");
    assert!(another("copy_beside_the_file", &file));
    assert_eq!(count(&Connection::open(&copy).unwrap()), 800);
}

#[test]
fn a_file_kept_for_itself_stays_locked() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("live.db");
    let tables = Connection::open(&file).unwrap();
    tables
        .execute_batch("CREATE TABLE note (body TEXT)")
        .unwrap();
    write(&tables, 50);
    assert!(!another("look_with_sqlite", &file));
    // Copying it here, or opening it again, must not give the lock up.
    let copy = folder.path().join("copy");
    assert!(Open::new().shared().copy(&file, &copy).is_err());
    assert!(Connection::open(&file).is_err());
    assert!(!another("look_with_sqlite", &file));
    write(&tables, 50);
    drop(tables);
    let tables = Connection::open(&file).unwrap();
    assert_eq!(count(&tables), 100);
}

#[test]
fn a_journal_sqlite_finished_is_no_hindrance() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("old.db");
    let sqlite = rusqlite::Connection::open(&file).unwrap();
    sqlite
        .execute_batch(
            "PRAGMA journal_mode = PERSIST; CREATE TABLE note (body TEXT);
             INSERT INTO note VALUES ('one');",
        )
        .unwrap();
    drop(sqlite);
    assert!(folder.path().join("old.db-journal").exists());
    let open = Open::new().shared();
    open.carry(&file).unwrap();
    assert_eq!(count(&open.at(&file).unwrap()), 1);
}

#[test]
#[ignore = "another program in the tests above"]
fn empty_the_log_and_write() {
    let tables = Open::new().shared().at(&told()).unwrap();
    tables
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    write(&tables, 500);
}

#[test]
#[ignore = "another program in the tests above"]
fn copy_beside_the_file() {
    let file = told();
    let copied = Open::new().copy(&file, &file.with_file_name("copy"));
    assert_eq!(copied.unwrap(), Copied::Whole);
}

#[test]
#[ignore = "another program in the tests above"]
fn look_with_sqlite() {
    let sqlite = rusqlite::Connection::open(told()).unwrap();
    let _: i64 = sqlite
        .query_row("SELECT count(*) FROM note", [], |row| row.get(0))
        .unwrap();
}
