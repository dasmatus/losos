//! A file one part of a program keeps for itself, and a change an older
//! program was cut off in: nothing here may cost a row.

use losos_db::{Connection, Error, Open};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

fn quick() -> Open {
    Open::new().wait(Duration::from_millis(50))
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
fn nothing_in_the_program_gives_the_lock_up() {
    for stale in [false, true] {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("live.db");
        if stale {
            quick().shared().at(&file).unwrap();
        }
        let kept = Connection::open(&file).unwrap();
        kept.execute_batch("CREATE TABLE note (body TEXT)").unwrap();
        let shared = quick().shared();
        assert!(matches!(shared.at(&file), Err(Error::Busy(_))));
        let reader = shared.clone().read_only();
        assert!(matches!(reader.at(&file), Err(Error::Busy(_))));
        assert!(matches!(shared.carry(&file), Err(Error::Busy(_))));
        let copy = folder.path().join("copy");
        assert!(matches!(quick().copy(&file, &copy), Err(Error::Busy(_))));
        assert!(!another("write_with_sqlite", &file), "stale: {stale}");
        drop(kept);
        shared.at(&file).unwrap();
    }
}

#[test]
fn a_change_sqlite_was_cut_off_in_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("old.db");
    quick().carry(&file).unwrap();
    assert!(!another("be_cut_off_in_a_change", &file));
    let count = "SELECT count(*) FROM note WHERE body = 'new'";
    for open in [quick(), quick().shared(), quick().shared().read_only()] {
        assert!(
            matches!(open.at(&file), Err(Error::File { .. })),
            "{open:?}"
        );
    }
    // SQLite takes the half change back, and then the file is fine.
    let sqlite = rusqlite::Connection::open(&file).unwrap();
    let new: i64 = sqlite.query_row(count, [], |row| row.get(0)).unwrap();
    assert_eq!(new, 0);
    drop(sqlite);
    quick().shared().at(&file).unwrap();
}

#[test]
fn threads_that_carry_at_once_wait_for_each_other() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("old.db");
    rusqlite::Connection::open(&file)
        .unwrap()
        .execute_batch("PRAGMA journal_mode = WAL; CREATE TABLE note (body TEXT)")
        .unwrap();
    let open = Open::new().shared().wait(Duration::from_secs(20));
    for _ in 0..100 {
        let mark = folder.path().join("old.db.turso");
        std::fs::remove_file(mark).unwrap_or_default();
        std::thread::scope(|threads| {
            for _ in 0..2 {
                threads.spawn(|| open.carry(&file).unwrap());
                threads.spawn(|| drop(open.at(&file).unwrap()));
            }
        });
    }
}

#[test]
#[ignore = "another program in the tests above"]
fn write_with_sqlite() {
    let sqlite = rusqlite::Connection::open(told()).unwrap();
    sqlite
        .execute("INSERT INTO note VALUES ('late')", [])
        .unwrap();
}

#[test]
#[ignore = "another program in the tests above"]
fn be_cut_off_in_a_change() {
    let sqlite = rusqlite::Connection::open(told()).unwrap();
    sqlite
        .execute_batch(
            "PRAGMA journal_mode = DELETE; CREATE TABLE note (body TEXT);
             WITH RECURSIVE many (n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM many WHERE n < 2000)
             INSERT INTO note SELECT 'old' FROM many;
             PRAGMA cache_size = 2; BEGIN; UPDATE note SET body = 'new';",
        )
        .unwrap();
    std::process::abort();
}
