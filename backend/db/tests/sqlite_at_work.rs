//! A file another process still has open with SQLite, as a backup an older
//! build started does.

use losos_db::{Carried, Error, Open};
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// A process with the file open, until it is killed.
struct Sqlite(Child);

impl Sqlite {
    fn start(file: &Path) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["hold_it_open", "--ignored", "--exact", "--nocapture"])
            .env("LOSOS_DB_FILE", file)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let said = BufReader::new(child.stdout.as_mut().unwrap());
        assert!(said.lines().any(|line| line.unwrap().ends_with("open")));
        Self(child)
    }

    fn stop(mut self) {
        self.0.kill().unwrap();
        self.0.wait().unwrap();
    }

    fn make(file: &Path) {
        rusqlite::Connection::open(file)
            .unwrap()
            .execute_batch(
                "PRAGMA journal_mode = WAL; CREATE TABLE kept (number INTEGER);
                 INSERT INTO kept VALUES (1), (2);",
            )
            .unwrap();
    }
}

#[test]
#[ignore = "the other process of the tests below"]
fn hold_it_open() {
    let file = std::env::var_os("LOSOS_DB_FILE").unwrap();
    let sqlite = rusqlite::Connection::open(file).unwrap();
    let rows: i64 = sqlite
        .query_row("SELECT count(*) FROM kept", [], |row| row.get(0))
        .unwrap();
    println!("\n{rows} rows open");
    std::thread::sleep(Duration::from_secs(60));
}

#[test]
fn it_is_not_taken_over_until_sqlite_is_done() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("busy.db");
    Sqlite::make(&file);
    let sqlite = Sqlite::start(&file);
    let open = Open::new().shared().wait(Duration::from_millis(200));
    assert!(matches!(open.carry(&file), Err(Error::Busy(_))));
    assert!(!folder.path().join("busy.db.before-turso").exists());
    sqlite.stop();
    assert_eq!(open.carry(&file).unwrap(), Carried::Over);
}

#[test]
fn it_is_not_copied_under_sqlite() {
    let folder = tempfile::tempdir().unwrap();
    let (file, to) = (folder.path().join("busy.db"), folder.path().join("copy"));
    Sqlite::make(&file);
    let sqlite = Sqlite::start(&file);
    let open = Open::new().wait(Duration::from_millis(200));
    assert!(matches!(open.copy(&file, &to), Err(Error::Busy(_))));
    sqlite.stop();
    open.copy(&file, &to).unwrap();
}

#[test]
fn sqlite_stays_out_while_the_service_runs() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("ours.db");
    Sqlite::make(&file);
    let open = Open::new().shared().wait(Duration::from_millis(200));
    open.carry(&file).unwrap();
    // Two connections, and the first may go: each keeps SQLite out.
    let first = open.at(&file).unwrap();
    let second = open.at(&file).unwrap();
    drop(first);
    second.execute("INSERT INTO kept VALUES (3)", []).unwrap();
    let look = rusqlite::Connection::open(&file).unwrap();
    look.busy_timeout(Duration::from_millis(50)).unwrap();
    let count = |sqlite: &rusqlite::Connection| {
        sqlite.query_row("SELECT count(*) FROM kept", [], |row| row.get::<_, i64>(0))
    };
    let refused = count(&look).unwrap_err().to_string();
    assert!(refused.contains("locked"), "{refused}");
    drop(look);
    second.execute("INSERT INTO kept VALUES (4)", []).unwrap();
    let to = folder.path().join("copy");
    open.copy(&file, &to).unwrap();
    drop(second);
    // Once the service stops, an older build may read it again.
    let after = rusqlite::Connection::open(&file).unwrap();
    assert_eq!(count(&after).unwrap(), 4);
}

#[test]
fn the_service_does_not_start_under_sqlite() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("theirs.db");
    Sqlite::make(&file);
    let sqlite = Sqlite::start(&file);
    let open = Open::new().shared().wait(Duration::from_millis(200));
    assert!(matches!(open.at(&file), Err(Error::Busy(_))));
    sqlite.stop();
    drop(open.at(&file).unwrap());
}
