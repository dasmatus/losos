//! What one query may make the box hold.

use super::super::{create_workbook, Store};
use super::QueryLimit;

fn workbook() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let book = create_workbook(dir.path(), "Budget").unwrap();
    let store = Store::open(dir.path(), &book.id).unwrap();
    (dir, store)
}

#[test]
fn a_blob_answers_as_one_string() {
    let (_dir, store) = workbook();
    let answer = store.query("SELECT x'00ff' AS b, 'a' AS t").unwrap();
    assert_eq!(answer["rows"][0][0], "X'00FF'");
    assert_eq!(answer["rows"][0][1], "a");
}

#[test]
fn sqlite_refuses_a_value_past_the_limit() {
    let (_dir, store) = workbook();
    let most = QueryLimit::ValueBytes as usize;
    // Its length alone would answer in a few bytes: the value is never made.
    let length = |bytes: usize| store.query(&format!("SELECT length(randomblob({bytes})) AS n"));
    assert_eq!(length(most).unwrap()["rows"][0][0], most);
    let refused = length(most + 1).unwrap_err();
    assert!(refused.contains("too big"), "{refused}");
}

#[test]
fn an_answer_past_its_room_is_refused() {
    let (_dir, store) = workbook();
    let rows = "WITH RECURSIVE r(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM r WHERE n < 9)
                SELECT printf('%100d', n) FROM r";
    assert!(store.query_within(rows, 4096).is_ok());
    let refused = store.query_within(rows, 1024).unwrap_err();
    assert!(refused.contains("too large"), "{refused}");
}

#[test]
fn a_wide_or_long_statement_is_refused() {
    let (_dir, store) = workbook();
    let wide = |count: usize| format!("SELECT {}", vec!["1"; count].join(","));
    assert!(store.query(&wide(QueryLimit::Columns as usize)).is_ok());
    assert!(store
        .query(&wide(QueryLimit::Columns as usize + 1))
        .is_err());
    let long = format!("SELECT '{}'", "a".repeat(QueryLimit::SqlBytes as usize));
    assert!(store.query(&long).is_err());
}

#[test]
fn five_hundred_rows_are_shown_and_the_rest_is_said() {
    let (_dir, store) = workbook();
    let rows = |count: usize| {
        store
            .query(&format!(
                "WITH RECURSIVE r(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM r WHERE n < {count})
                 SELECT n FROM r"
            ))
            .unwrap()
    };
    assert_eq!(rows(500)["truncated"], false);
    let cut = rows(501);
    assert_eq!(cut["truncated"], true);
    assert_eq!(cut["rows"].as_array().unwrap().len(), 500);
}
