//! The query view runs the owner's own SQL, so its guard is what keeps a
//! query from writing, reaching another file or loading code: each kind of
//! smuggling is refused, and a plain SELECT still answers.

use super::{create_workbook, Store};

fn workbook() -> (tempfile::TempDir, Store, String) {
    let dir = tempfile::tempdir().unwrap();
    let book = create_workbook(dir.path(), "Budget").unwrap();
    let mut store = Store::open(dir.path(), &book.id).unwrap();
    let sheet = store.create_sheet("Data").unwrap();
    (dir, store, format!("\"s_{}\"", sheet.id))
}

fn refused(store: &Store, sql: &str) {
    assert!(store.query(sql).is_err(), "taken: {sql}");
}

#[test]
fn a_plain_select_answers() {
    let (_dir, store, table) = workbook();
    assert!(store.query("SELECT 1 AS one").is_ok());
    assert!(store.query(&format!("SELECT * FROM {table}")).is_ok());
    assert!(store
        .query(&format!(
            "WITH t AS (SELECT * FROM {table}) SELECT * FROM t"
        ))
        .is_ok());
}

#[test]
fn attach_and_pragmas_are_refused() {
    let (dir, store, _) = workbook();
    let other = dir.path().join("other.db");
    refused(
        &store,
        &format!("ATTACH DATABASE '{}' AS o", other.display()),
    );
    refused(&store, "attach 'x.db' as o");
    refused(
        &store,
        "SELECT 1 FROM (SELECT 1) WHERE 0 OR 'x' IN (ATTACH 'x')",
    );
    refused(&store, "PRAGMA writable_schema=ON");
    refused(&store, "SELECT * FROM pragma_writable_schema");
    refused(&store, "WITH p AS (SELECT 1) PRAGMA writable_schema = 1");
    refused(&store, "SELECT writable_schema FROM sqlite_master");
    assert!(!other.exists(), "ATTACH made a file");
}

#[test]
fn loading_code_is_refused() {
    let (_dir, store, _) = workbook();
    refused(&store, "SELECT load_extension('/tmp/evil.so')");
    refused(&store, "SELECT LOAD_EXTENSION('/tmp/evil')");
    refused(&store, "SELECT load_extension ('/tmp/evil', 'entry')");
}

#[test]
fn a_second_statement_is_refused() {
    let (_dir, store, table) = workbook();
    refused(&store, "SELECT 1; SELECT 2");
    refused(&store, "SELECT 1;");
    refused(&store, &format!("SELECT 1; DELETE FROM {table}"));
    refused(&store, &format!("SELECT 1;\nDROP TABLE {table}"));
    refused(&store, "SELECT 1; ATTACH 'x.db' AS o");
}

#[test]
fn comments_cannot_hide_a_statement() {
    let (_dir, store, table) = workbook();
    refused(&store, "SELECT 1 -- ; DROP TABLE x");
    refused(&store, "SELECT 1 /* ; DELETE */");
    refused(&store, "SELECT /**/ 1");
    refused(&store, "SELECT 1 */");
    refused(&store, &format!("SELECT 1 --\nUNION SELECT * FROM {table}"));
    refused(&store, "/* x */ SELECT 1");
    refused(&store, "-- x\nSELECT 1");
}

#[test]
fn writes_are_refused_whatever_their_case() {
    let (_dir, store, table) = workbook();
    refused(&store, &format!("DELETE FROM {table}"));
    refused(&store, &format!("delete from {table}"));
    refused(&store, &format!("WITH x AS (SELECT 1) DELETE FROM {table}"));
    refused(
        &store,
        &format!("WITH x AS (SELECT 1) INSERT INTO {table} DEFAULT VALUES"),
    );
    refused(
        &store,
        &format!("WITH x AS (SELECT 1) UPDATE {table} SET row = 1"),
    );
    refused(&store, "VACUUM INTO '/tmp/copy.db'");
    refused(&store, "CREATE TABLE t (a)");
    refused(&store, "");
    refused(&store, "   ");
}
