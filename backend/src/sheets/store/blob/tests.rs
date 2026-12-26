//! A BLOB cell is one string, not a list of numbers.

use super::super::json_value;
use super::BlobText;
use rusqlite::types::Value as Sql;

#[test]
fn a_blob_is_one_string() {
    assert_eq!(BlobText::literal(&[]), "X''");
    assert_eq!(json_value(Sql::Blob(vec![0x00, 0xff])), "X'00FF'");
}
