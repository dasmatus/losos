//! `losos-db copy` beside a service that has the file open.

use losos_db::{Connection, Open};
use std::path::Path;
use std::process::Command;

/// The program under test.
struct Copy;

impl Copy {
    fn take(from: &Path, to: &Path) -> bool {
        Self::ends(from, to) == 0
    }

    fn ends(from: &Path, to: &Path) -> i32 {
        let program = env!("CARGO_BIN_EXE_losos-db");
        let mut run = Command::new(program);
        run.arg("copy").args([from, to]);
        run.status().unwrap().code().unwrap()
    }

    fn count(path: &Path) -> i64 {
        Connection::open(path)
            .unwrap()
            .query_row("SELECT count(*) FROM note", [], |row| row.get(0))
            .unwrap()
    }
}

#[test]
fn a_copy_is_taken_while_the_service_writes() {
    let folder = tempfile::tempdir().unwrap();
    let (live, copy) = (folder.path().join("live.db"), folder.path().join("copy.db"));
    let service = Open::new().shared().at(&live).unwrap();
    service
        .execute_batch("CREATE TABLE note (body TEXT); INSERT INTO note VALUES ('one');")
        .unwrap();
    assert!(Copy::take(&live, &copy));
    service
        .execute("INSERT INTO note VALUES ('two')", [])
        .unwrap();
    assert_eq!(Copy::count(&copy), 1);
    // A copy already there is never written over.
    assert!(!Copy::take(&live, &copy));
    let later = folder.path().join("later.db");
    assert!(Copy::take(&live, &later));
    assert_eq!(Copy::count(&later), 2);
}

#[test]
fn an_older_builds_file_is_copied_and_left_alone() {
    for journal in ["WAL", "DELETE"] {
        let folder = tempfile::tempdir().unwrap();
        let (live, left) = (folder.path().join("live"), folder.path().join("left"));
        let sqlite = rusqlite::Connection::open(&live).unwrap();
        sqlite
            .execute_batch(&format!(
                "PRAGMA journal_mode = {journal}; CREATE TABLE note (body TEXT);
                 INSERT INTO note VALUES ('one'), ('two'), ('three');"
            ))
            .unwrap();
        std::fs::copy(&live, &left).unwrap();
        if journal == "WAL" {
            std::fs::copy(
                folder.path().join("live-wal"),
                folder.path().join("left-wal"),
            )
            .unwrap();
        }
        let before = std::fs::read(&left).unwrap();
        let copy = folder.path().join("copy");
        assert!(Copy::take(&left, &copy), "{journal}");
        assert_eq!(Copy::count(&copy), 3, "{journal}");
        assert_eq!(std::fs::read(&left).unwrap(), before, "{journal}");
        assert!(!folder.path().join("left-tshm").exists(), "{journal}");
    }
}

#[test]
fn a_file_its_service_keeps_for_itself_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let (live, copy) = (folder.path().join("live.db"), folder.path().join("copy.db"));
    let service = Connection::open(&live).unwrap();
    service
        .execute_batch("CREATE TABLE note (body TEXT); INSERT INTO note VALUES ('one');")
        .unwrap();
    assert!(!Copy::take(&live, &copy));
    assert!(!copy.exists());
    // Asking did not take the file away from its service.
    assert!(!Copy::take(&live, &copy));
    drop(service);
    assert!(Copy::take(&live, &copy));
    assert_eq!(Copy::count(&copy), 1);
}

#[test]
fn a_damaged_file_is_copied_with_an_exit_code_of_its_own() {
    let folder = tempfile::tempdir().unwrap();
    let (live, copy) = (folder.path().join("live.db"), folder.path().join("copy.db"));
    let service = Connection::open(&live).unwrap();
    service
        .execute_batch("CREATE TABLE note (body TEXT); INSERT INTO note VALUES ('one');")
        .unwrap();
    drop(service);
    assert!(Copy::take(&live, &folder.path().join("before.db")));
    let mut bytes = std::fs::read(folder.path().join("before.db")).unwrap();
    bytes[4096..8192].fill(0x5a);
    let broken = folder.path().join("broken.db");
    std::fs::write(&broken, &bytes).unwrap();
    assert_eq!(Copy::ends(&broken, &copy), 3);
    assert_eq!(std::fs::read(&copy).unwrap(), bytes);
    assert_eq!(Copy::ends(&folder.path().join("none.db"), &copy), 1);
}
