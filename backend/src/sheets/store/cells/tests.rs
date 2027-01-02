use super::super::{create_workbook, Field, FieldKind, Store};
use losos_workbook_core::requests::{CellInput, ColumnInput};
use serde_json::{json, Value};
use tempfile::TempDir;

mod emptied;

/// A sheet with one number column, "Qty" in A, and what is asked of it.
struct Book {
    _dir: TempDir,
    store: Store,
    sheet: String,
    qty: String,
}

impl Book {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let id = create_workbook(dir.path(), "Budget").unwrap().into_id();
        let mut store = Store::open(dir.path(), &id).unwrap();
        let sheet = store.create_sheet("Data").unwrap().id().clone();
        let field = store.add_field(&sheet, "Qty", FieldKind::Number).unwrap();
        let qty = field.id().clone();
        store.set_cell(&sheet, 1, &qty, &json!(4)).unwrap();
        let book = Self {
            _dir: dir,
            store,
            sheet,
            qty,
        };
        assert_eq!(book.places(), [0]);
        book
    }

    /// An id as the page makes one.
    fn id(place: usize) -> String {
        format!("{place:016x}")
    }

    fn write(
        &mut self,
        columns: &[(&str, usize)],
        cells: &[(u64, &str, Value)],
    ) -> Result<Value, String> {
        let columns: Vec<_> = columns
            .iter()
            .map(|(id, place)| ColumnInput::new((*id).to_string(), *place))
            .collect();
        let cells: Vec<_> = cells
            .iter()
            .map(|(row, field, value)| CellInput::new(*row, (*field).to_string(), value.clone()))
            .collect();
        self.store.set_cells(&self.sheet, &columns, &cells)
    }

    fn fields(&self) -> Vec<Field> {
        self.store.fields(&self.sheet).unwrap()
    }

    fn places(&self) -> Vec<usize> {
        self.fields().iter().map(|field| field.position).collect()
    }

    /// What the grid shows at a place and a row; null if there is no cell.
    fn shown(&self, row: u64, place: usize) -> Value {
        let fields = self.fields();
        let Some(field) = fields.iter().find(|field| field.position == place) else {
            return Value::Null;
        };
        let rows = self.store.rows(&self.sheet).unwrap();
        rows.iter()
            .find(|one| one["_row"] == json!(row))
            .map_or(Value::Null, |one| {
                one["cells"][field.column()]["value"].clone()
            })
    }
}

#[test]
fn a_cell_in_z_makes_only_z() {
    let mut book = Book::new();
    let zed = Book::id(25);
    let answer = book
        .write(&[(&zed, 25)], &[(7, &zed, json!("far"))])
        .unwrap();
    assert_eq!(answer["fields"].as_array().unwrap().len(), 2);
    assert_eq!(book.places(), [0, 25]);
    let field = &book.fields()[1];
    assert_eq!((field.name().as_str(), field.kind()), ("Z", FieldKind::Any));
    assert_eq!(*field.id(), zed);
    assert_eq!(book.shown(7, 25), json!("far"));
    // Two columns and two rows are in the file, not 26 and 7.
    assert_eq!(book.store.rows(&book.sheet).unwrap().len(), 2);
    assert_eq!(book.store.csv(&book.sheet).unwrap().lines().count(), 3);
}

#[test]
fn an_open_column_takes_numbers_text_and_formulas() {
    let mut book = Book::new();
    let col = Book::id(1);
    book.write(
        &[(&col, 1)],
        &[
            (1, &col, json!("=A1*2")),
            (2, &col, json!(1.5)),
            (3, &col, json!("007")),
        ],
    )
    .unwrap();
    assert_eq!(book.shown(1, 1).as_f64(), Some(8.0));
    assert_eq!(book.shown(2, 1), json!(1.5));
    assert_eq!(book.shown(3, 1), json!("007"));
    // A formula may name a column nobody has written in.
    let qty = Book::id(2);
    book.write(&[(&qty, 2)], &[(1, &qty, json!("=A1+Y1"))])
        .unwrap();
    assert_eq!(book.shown(1, 2).as_f64(), Some(4.0));
}

#[test]
fn two_people_share_the_column_the_first_one_made() {
    let mut book = Book::new();
    let (first, second) = (Book::id(7), Book::id(8));
    book.write(&[(&first, 25)], &[(1, &first, json!("one"))])
        .unwrap();
    book.write(&[(&second, 25)], &[(2, &second, json!("two"))])
        .unwrap();
    assert_eq!(book.places(), [0, 25]);
    assert_eq!(*book.fields()[1].id(), first);
    assert_eq!(book.shown(1, 25), json!("one"));
    assert_eq!(book.shown(2, 25), json!("two"));
}

#[test]
fn a_refused_write_leaves_nothing() {
    let mut book = Book::new();
    let (qty, col) = (book.qty.clone(), Book::id(3));
    for refused in [json!("=1; DROP TABLE x"), json!({ "a": 1 })] {
        let cells = [(1, qty.as_str(), json!(9)), (1, col.as_str(), refused)];
        assert!(book.write(&[(&col, 3)], &cells).is_err());
    }
    assert!(book.write(&[(&col, 256)], &[(1, &col, json!(1))]).is_err());
    assert!(book.write(&[("x\" y", 3)], &[]).is_err());
    assert!(book.write(&[], &[(1, &col, json!(1))]).is_err());
    assert_eq!(book.places(), [0]);
    assert_eq!(book.shown(1, 0).as_f64(), Some(4.0));
}

#[test]
fn taking_the_only_value_back_takes_the_column_too() {
    let mut book = Book::new();
    let col = Book::id(25);
    let cell = |value: Value| [(9, "0000000000000019", value)];
    book.write(&[(&col, 25)], &cell(json!("oops"))).unwrap();
    book.write(&[(&col, 25)], &cell(Value::Null)).unwrap();
    assert_eq!(book.places(), [0]);
    assert_eq!(book.store.rows(&book.sheet).unwrap().len(), 1);
    // Redo brings it back under the same id.
    book.write(&[(&col, 25)], &cell(json!("oops"))).unwrap();
    assert_eq!(*book.fields()[1].id(), col);
    // A column someone named stays, empty or not.
    book.store.rename_field(&book.sheet, &col, "Notes").unwrap();
    book.write(&[], &cell(Value::Null)).unwrap();
    assert_eq!(book.places(), [0, 25]);
}
