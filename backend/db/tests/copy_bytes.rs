//! A copy does not need the engine to understand the tables: what SQLite
//! alone can read, and what is damaged, is copied byte for byte.

use losos_db::{Connection, Copied, Open};
use std::path::{Path, PathBuf};

struct Left {
    folder: tempfile::TempDir,
}

impl Left {
    /// A file as a power cut leaves it: `script` ran, and the log beside the
    /// file was not folded in.
    fn by(script: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let live = folder.path().join("live");
        let sqlite = rusqlite::Connection::open(&live).unwrap();
        sqlite
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;")
            .unwrap();
        sqlite.execute_batch(script).unwrap();
        for ending in ["", "-wal"] {
            let names = [format!("live{ending}"), format!("left{ending}")];
            std::fs::copy(folder.path().join(&names[0]), folder.path().join(&names[1])).unwrap();
        }
        Self { folder }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    fn copied(&self) -> Copied {
        let copied = Open::new().copy(&self.file("left"), &self.file("copy"));
        let copied = copied.unwrap();
        for ending in ["-wal", "-tshm", ".bytes", ".bytes-wal"] {
            assert!(!self.file(&format!("copy{ending}")).exists(), "{ending}");
        }
        copied
    }
}

fn number(path: &Path, question: &str) -> i64 {
    let sqlite = rusqlite::Connection::open(path).unwrap();
    let sound: String = sqlite
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(sound, "ok");
    sqlite.query_row(question, [], |row| row.get(0)).unwrap()
}

#[test]
fn a_log_is_folded_in_as_sqlite_folds_it() {
    let left = Left::by(
        "CREATE TABLE note (id INTEGER PRIMARY KEY, body TEXT);
         WITH RECURSIVE up(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM up WHERE n < 3000)
         INSERT INTO note SELECT n, hex(randomblob(200)) FROM up;
         CREATE INDEX by_body ON note (body);
         UPDATE note SET body = 'changed' WHERE id % 3 = 0;
         DELETE FROM note WHERE id > 1000;
         VACUUM;",
    );
    assert_eq!(left.copied(), Copied::Whole);
    let copy = left.file("copy");
    assert_eq!(number(&copy, "SELECT count(*) FROM note"), 1000);
    let changed = "SELECT count(*) FROM note WHERE body = 'changed'";
    assert_eq!(number(&copy, changed), 333);
}

#[test]
fn an_unfinished_end_of_the_log_is_left_out() {
    let left = Left::by(
        "CREATE TABLE note (body TEXT); INSERT INTO note VALUES ('one');
         INSERT INTO note VALUES ('two');",
    );
    let log = std::fs::File::options()
        .write(true)
        .open(left.file("left-wal"))
        .unwrap();
    log.set_len(log.metadata().unwrap().len() - 100).unwrap();
    assert_eq!(left.copied(), Copied::Whole);
    assert_eq!(number(&left.file("copy"), "SELECT count(*) FROM note"), 1);
}

/// After a restart the log is written again from its start, and older
/// frames stay behind the new ones. Both engines leave such logs.
#[test]
fn older_frames_behind_a_restart_are_left_out() {
    let make = "CREATE TABLE note (id INTEGER PRIMARY KEY, body TEXT);
        WITH RECURSIVE up(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM up WHERE n < 2000)
        INSERT INTO note SELECT n, hex(randomblob(100)) FROM up;";
    let change = "UPDATE note SET body = 'new' WHERE id = 7;";
    let left = Left::by(&format!("{make} PRAGMA wal_checkpoint(RESTART); {change}"));
    assert_eq!(left.copied(), Copied::Whole);
    let new = "SELECT count(*) FROM note WHERE body = 'new' AND id = 7";
    assert_eq!(number(&left.file("copy"), new), 1);
    assert_eq!(
        number(&left.file("copy"), "SELECT count(*) FROM note"),
        2000
    );

    let ours = left.file("ours");
    let tables = Open::new().shared().at(&ours).unwrap();
    tables.execute_batch(make).unwrap();
    tables
        .query_row("PRAGMA wal_checkpoint(RESTART)", [], |_| Ok(()))
        .unwrap();
    tables.execute_batch(change).unwrap();
    let copy = left.file("ours-copy");
    let copied = Open::new().copy(&ours, &copy).unwrap();
    assert_eq!(copied, Copied::Whole);
    let read = |tables: &Connection| -> String {
        tables
            .query_row("SELECT group_concat(id || body) FROM note", [], |row| {
                row.get(0)
            })
            .unwrap()
    };
    assert_eq!(read(&Connection::open(&copy).unwrap()), read(&tables));
}

#[test]
fn tables_only_sqlite_reads_are_copied() {
    let left = Left::by(
        "CREATE VIRTUAL TABLE pages USING fts5(body);
         INSERT INTO pages VALUES ('salmon run'), ('river');
         CREATE TABLE note (body TEXT); INSERT INTO note VALUES (CAST(x'ff41' AS TEXT));
         CREATE VIEW seen AS SELECT body FROM note;
         CREATE TRIGGER add_seen INSTEAD OF INSERT ON seen
         BEGIN INSERT INTO note VALUES (new.body); END;",
    );
    left.copied();
    let copy = left.file("copy");
    let found = "SELECT count(*) FROM pages WHERE pages MATCH 'salmon'";
    assert_eq!(number(&copy, found), 1);
    let kept = "SELECT count(*) FROM note WHERE CAST(body AS BLOB) = x'ff41'";
    assert_eq!(number(&copy, kept), 1);
}

#[test]
fn a_damaged_file_is_copied_and_said_to_be_damaged() {
    let left = Left::by(
        "CREATE TABLE note (body TEXT); CREATE TABLE sound (body TEXT);
         INSERT INTO sound VALUES ('still here');
         INSERT INTO note VALUES (hex(randomblob(9000)));",
    );
    let sqlite = rusqlite::Connection::open(left.file("left")).unwrap();
    let root: u64 = sqlite
        .query_row(
            "SELECT rootpage FROM sqlite_schema WHERE name = 'note'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap()
        .try_into()
        .unwrap();
    drop(sqlite);
    let tables = std::fs::File::options()
        .write(true)
        .open(left.file("left"))
        .unwrap();
    std::os::unix::fs::FileExt::write_all_at(&tables, &[0x5a; 4096], (root - 1) * 4096).unwrap();
    drop(tables);
    assert!(matches!(left.copied(), Copied::Unread(_)));
    assert_eq!(
        std::fs::read(left.file("copy")).unwrap(),
        std::fs::read(left.file("left")).unwrap()
    );
    let copy = Connection::open(left.file("copy")).unwrap();
    let kept: String = copy
        .query_row("SELECT body FROM sound", [], |row| row.get(0))
        .unwrap();
    assert_eq!(kept, "still here");
}
