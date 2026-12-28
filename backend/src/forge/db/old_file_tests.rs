//! A `git.db` an older build wrote with SQLite, opened by this one.

use super::{Index, Signed, Store, MIGRATIONS};
use rusqlite::types::Value;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

/// A database of the build that knew the first `version` migrations.
fn old_file(folder: &Path, version: usize) -> PathBuf {
    let live = folder.join("live.db");
    let old = Connection::open(&live).unwrap();
    old.pragma_update(None, "journal_mode", "WAL").unwrap();
    // The schema is in the file, the rows only in its log.
    upgrade_with_sqlite(&old, version);
    old.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    old.execute_batch(include_str!("old_people.sql")).unwrap();
    if version >= 2 {
        old.execute_batch(include_str!("old_issues.sql")).unwrap();
    }
    // Copied while it is open: what a box that lost power has on its disk.
    let path = folder.join("git.db");
    std::fs::copy(&live, &path).unwrap();
    std::fs::copy(folder.join("live.db-wal"), folder.join("git.db-wal")).unwrap();
    assert!(std::fs::metadata(folder.join("git.db-wal")).unwrap().len() > 0);
    path
}

fn upgrade_with_sqlite(db: &Connection, version: usize) {
    let from: i64 = db
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    for sql in &MIGRATIONS[from.index()..version] {
        db.execute_batch(sql).unwrap();
    }
    db.pragma_update(None, "user_version", version.signed())
        .unwrap();
}

/// Every table's rows and every definition, as SQLite reads them.
fn contents(db: &Connection) -> Vec<(String, Vec<Vec<Value>>)> {
    let mut names = db
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    let tables = names.query_map([], |row| row.get(0)).unwrap();
    let mut all: Vec<(String, Vec<Vec<Value>>)> = tables
        .map(|name| {
            let name: String = name.unwrap();
            let found = rows(db, &format!("SELECT * FROM \"{name}\" ORDER BY 1, 2"));
            (name, found)
        })
        .collect();
    let definitions = "SELECT type, name, tbl_name FROM sqlite_master ORDER BY 1, 2";
    all.push(("definitions".into(), rows(db, definitions)));
    all
}

fn rows(db: &Connection, sql: &str) -> Vec<Vec<Value>> {
    let mut statement = db.prepare(sql).unwrap();
    let width = statement.column_count();
    let found = statement.query_map([], |row| (0..width).map(|at| row.get(at)).collect());
    found.unwrap().map(Result::unwrap).collect()
}

fn checked(path: &Path) -> Connection {
    let db = Connection::open(path).unwrap();
    let whole = rows(&db, "PRAGMA integrity_check");
    assert_eq!(whole, [[Value::Text("ok".into())]]);
    assert_eq!(rows(&db, "PRAGMA foreign_key_check").len(), 0);
    db
}

#[test]
fn every_older_version_comes_over_as_sqlite_would_have_moved_it() {
    for version in 1..=MIGRATIONS.len() {
        let (moved, reference) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let path = old_file(moved.path(), version);
        drop(Store::open(&path).unwrap());

        let expected = Connection::open(old_file(reference.path(), version)).unwrap();
        upgrade_with_sqlite(&expected, MIGRATIONS.len());
        assert_eq!(
            contents(&checked(&path)),
            contents(&expected),
            "from version {version}"
        );
    }
}

#[test]
fn an_old_file_keeps_working_after_the_move() {
    let folder = tempfile::tempdir().unwrap();
    let path = old_file(folder.path(), MIGRATIONS.len());
    {
        let store = Store::open(&path).unwrap();
        let owner = store.user("NOTSHARED").unwrap().unwrap();
        assert_eq!(*owner.full_name(), "Juraj Sedliačik");
        let taken = store.create_token(owner.id(), "laptop", &[]).unwrap_err();
        assert!(taken.downcast_ref::<super::Exists>().is_some());
        // New rows get ids after the old ones.
        assert_eq!(store.ensure_user("zuzana", "", "").unwrap().id(), 8);
        // Deleting a repository takes what hangs off it along.
        let gone = store.conn().execute("DELETE FROM repos WHERE id = 3", []);
        assert_eq!(gone.unwrap(), 1);
    }
    let store = Store::open(&path).unwrap();
    assert_eq!(store.user("zuzana").unwrap().unwrap().id(), 8);
    drop(store);
    assert!(folder.path().join("git.db.before-turso").exists());
    let left = checked(&path);
    for table in ["collaborators", "issues", "issue_comments"] {
        assert_eq!(
            rows(&left, &format!("SELECT * FROM {table}")).len(),
            0,
            "{table}"
        );
    }
}
