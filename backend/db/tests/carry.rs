//! Files an older build made with SQLite, taken over.

use losos_db::{Carried, Connection, Open};
use std::path::Path;

/// An older build's file whose newest rows are only in its log.
struct Older;

impl Older {
    fn make(folder: &Path) -> std::path::PathBuf {
        let (live, left) = (folder.join("live"), folder.join("left.db"));
        let sqlite = rusqlite::Connection::open(&live).unwrap();
        sqlite
            .execute_batch(
                "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;
                 CREATE TABLE people (id INTEGER PRIMARY KEY, name TEXT UNIQUE, face BLOB);",
            )
            .unwrap();
        for number in 0..500 {
            sqlite
                .execute(
                    "INSERT INTO people (name, face) VALUES (?1, ?2)",
                    rusqlite::params![format!("person {number}"), vec![7_u8; 900]],
                )
                .unwrap();
        }
        // As a power cut leaves them: the log was never written back.
        std::fs::copy(&live, &left).unwrap();
        std::fs::copy(folder.join("live-wal"), folder.join("left.db-wal")).unwrap();
        left
    }

    fn count(path: &Path) -> i64 {
        let sqlite = rusqlite::Connection::open(path).unwrap();
        let sound: String = sqlite
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        assert_eq!(sound, "ok");
        sqlite
            .query_row("SELECT count(*) FROM people", [], |row| row.get(0))
            .unwrap()
    }
}

#[test]
fn every_row_comes_over_and_the_old_file_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    let path = Older::make(folder.path());
    assert_eq!(Open::new().carry(&path).unwrap(), Carried::Over);
    let connection = Connection::open(&path).unwrap();
    connection
        .execute("INSERT INTO people (name) VALUES ('new')", [])
        .unwrap();
    let count: i64 = connection
        .query_row("SELECT count(*) FROM people", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 501);
    drop(connection);
    assert_eq!(Open::new().carry(&path).unwrap(), Carried::Already);
    assert_eq!(Older::count(&path), 501);
    assert_eq!(
        Older::count(&folder.path().join("left.db.before-turso")),
        500
    );
}

#[test]
fn a_file_not_there_yet_leaves_no_copy() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("new.db");
    assert_eq!(Open::new().carry(&path).unwrap(), Carried::New);
    drop(Connection::open(&path).unwrap());
    assert_eq!(Open::new().carry(&path).unwrap(), Carried::Already);
    assert!(!folder.path().join("new.db.before-turso").exists());
}

#[test]
fn a_damaged_file_is_refused_and_tried_again() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("bad.db");
    std::fs::write(&path, vec![0xAB; 8192]).unwrap();
    for _ in 0..2 {
        Open::new().carry(&path).unwrap_err();
    }
    assert_eq!(std::fs::read(&path).unwrap(), vec![0xAB; 8192]);
}

#[test]
fn a_file_that_shrinks_by_itself_is_only_read() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("volume.db");
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "PRAGMA auto_vacuum = INCREMENTAL; CREATE TABLE blocks (place INTEGER PRIMARY KEY);
             INSERT INTO blocks VALUES (4);",
        )
        .unwrap();
    let Err(refused) = Connection::open(&path) else {
        panic!("opened for writing");
    };
    assert!(refused.to_string().contains("auto_vacuum"), "{refused}");
    // Nor carried over: nothing is left beside it.
    Open::new().carry(&path).unwrap_err();
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
    let place: i64 = Open::new()
        .read_only()
        .at(&path)
        .unwrap()
        .query_row("SELECT place FROM blocks", [], |row| row.get(0))
        .unwrap();
    assert_eq!(place, 4);
}

#[test]
fn a_restored_file_leaves_the_first_copy_alone() {
    let folder = tempfile::tempdir().unwrap();
    let path = Older::make(folder.path());
    Open::new().carry(&path).unwrap();
    let kept = folder.path().join("left.db.before-turso");
    let first = std::fs::read(&kept).unwrap();
    // As a restore does: the mark and the old log go, the file is replaced.
    for side in ["left.db.turso", "left.db-wal"] {
        std::fs::remove_file(folder.path().join(side)).unwrap();
    }
    let restored = tempfile::tempdir().unwrap();
    let source = Older::make(restored.path());
    let sqlite = rusqlite::Connection::open(source).unwrap();
    sqlite
        .execute("DELETE FROM people WHERE id > 100", [])
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    let to = path.to_str().unwrap();
    sqlite.execute("VACUUM INTO ?1", [to]).unwrap();
    assert_eq!(Open::new().carry(&path).unwrap(), Carried::Over);
    assert_eq!(Older::count(&path), 100);
    assert_eq!(std::fs::read(&kept).unwrap(), first);
    // The restored file has rows the first copy lacks, so it is kept too.
    let second = folder.path().join("left.db.before-turso.2");
    assert_eq!(Older::count(&second), 100);
}

#[test]
fn trying_again_takes_no_more_room() {
    let folder = tempfile::tempdir().unwrap();
    let path = Older::make(folder.path());
    for _ in 0..3 {
        Open::new().carry(&path).unwrap();
        // As a power cut just before the mark is written leaves it.
        std::fs::write(folder.path().join("left.db.turso"), "").unwrap();
    }
    assert!(!folder.path().join("left.db.before-turso.2").exists());
    // A log whose tables never got their name is not a set.
    std::fs::remove_file(folder.path().join("left.db.before-turso")).unwrap();
    std::fs::write(folder.path().join("left.db.before-turso-wal"), "cut").unwrap();
    Open::new().carry(&path).unwrap();
    let kept = folder.path().join("left.db.before-turso");
    assert_eq!(Older::count(&kept), 500);
}

#[test]
fn a_change_cut_off_in_a_journal_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let path = Older::make(folder.path());
    std::fs::write(folder.path().join("left.db-journal"), [7; 512]).unwrap();
    let refused = Open::new().carry(&path).unwrap_err().to_string();
    assert!(refused.contains("-journal"), "{refused}");
}

#[test]
fn two_programs_at_once_carry_it_once() {
    let folder = tempfile::tempdir().unwrap();
    let path = Older::make(folder.path());
    let both: Vec<_> = (0..2)
        .map(|_| {
            let path = path.clone();
            std::thread::spawn(move || Open::new().carry(&path).unwrap())
        })
        .collect();
    let mut found: Vec<_> = both.into_iter().map(|each| each.join().unwrap()).collect();
    found.sort_by_key(|each| *each == Carried::Already);
    assert_eq!(found, [Carried::Over, Carried::Already]);
}
