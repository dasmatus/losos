//! Styles, merges and removed columns around empty cells.

use super::Book;
use crate::sheets::store::FieldKind;
use losos_workbook_core::requests::ColumnInput;
use serde_json::{json, Value};

#[test]
fn a_styled_or_merged_empty_cell_is_shown_and_can_go_again() {
    let mut book = Book::new();
    let col = Book::id(4);
    let sheet = book.sheet.clone();
    let wanted = [ColumnInput::new(col.clone(), 4)];
    book.store.ensure_columns(&sheet, &wanted).unwrap();
    let style = |value: Value| json!([{ "row": 30, "field": col, "style": value }]);
    book.store
        .set_styles(&sheet, &style(json!({ "bold": true })))
        .unwrap();
    let column = book.fields()[1].column().clone();
    let rows = book.store.rows(&sheet).unwrap();
    assert_eq!(rows[1]["_row"], json!(30));
    assert_eq!(rows[1]["cells"][&column]["style"]["bold"], json!(true));
    book.store.set_styles(&sheet, &style(Value::Null)).unwrap();
    assert_eq!(book.places(), [0]);
    // A merge counts places, so it may reach over columns nobody wrote in.
    let qty = book.qty.clone();
    book.store.set_merge(&sheet, 40, &qty, 2, 3).unwrap();
    let rows = book.store.rows(&sheet).unwrap();
    assert_eq!(rows[1]["cells"]["c0"]["merge"]["colspan"], json!(3));
    book.store.clear_merge(&sheet, 40, &qty).unwrap();
    assert_eq!(book.store.rows(&sheet).unwrap().len(), 1);
}

#[test]
fn a_removed_column_leaves_its_place() {
    let mut book = Book::new();
    let (mid, last) = (Book::id(1), Book::id(2));
    book.write(
        &[(&mid, 1), (&last, 2)],
        &[(1, &mid, json!(5)), (1, &last, json!("=A1+1"))],
    )
    .unwrap();
    let sheet = book.sheet.clone();
    book.store.remove_field(&sheet, &mid).unwrap();
    assert_eq!(book.places(), [0, 2]);
    assert_eq!(book.shown(1, 2).as_f64(), Some(5.0));
    // The next named column takes the empty place, and works.
    let added = book
        .store
        .add_field(&sheet, "New", FieldKind::Text)
        .unwrap();
    assert_eq!(added.position, 1);
    book.store
        .set_cell(&sheet, 1, added.id(), &json!("yes"))
        .unwrap();
    assert_eq!(book.shown(1, 1), json!("yes"));
}

#[test]
fn a_cell_of_any_kind_can_be_emptied() {
    let mut book = Book::new();
    let sheet = book.sheet.clone();
    for kind in ["text", "number", "boolean", "date", "formula", "mdx"] {
        let kind = FieldKind::parse(kind).unwrap();
        let field = book.store.add_field(&sheet, "New", kind).unwrap();
        book.store
            .set_cell(&sheet, 1, field.id(), &Value::Null)
            .unwrap();
        assert_eq!(book.shown(1, field.position), Value::Null);
    }
}
