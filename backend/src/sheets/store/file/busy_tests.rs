//! Many requests on one workbook at the same time.

use super::super::{create_workbook, FieldKind, Store, Workbook};
use serde_json::json;
use std::fs;

/// A workbook with one number column, for the tests of many requests.
struct Busy {
    dir: tempfile::TempDir,
    book: String,
    sheet: String,
    field: String,
}

impl Busy {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let book = create_workbook(dir.path(), "Busy").unwrap().id;
        let mut store = Store::open(dir.path(), &book).unwrap();
        let sheet = store.create_sheet("One").unwrap().id;
        let field = store.add_field(&sheet, "Qty", FieldKind::Number).unwrap();
        let field = field.id;
        drop(store);
        Self {
            dir,
            book,
            sheet,
            field,
        }
    }

    fn open(&self) -> Store {
        Store::open(self.dir.path(), &self.book).unwrap()
    }

    fn set(&self, row: u64, value: u64) {
        self.open()
            .set_cell(&self.sheet, row, &self.field, &json!(value))
            .unwrap();
    }
}

#[test]
fn a_list_of_the_workbooks_refuses_nobodys_edit() {
    let busy = Busy::new();
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                for _ in 0..300 {
                    let books = Workbook::all(busy.dir.path()).unwrap();
                    assert_eq!(books[0].name, "Busy");
                }
            });
        }
        for turn in 1..=300 {
            busy.set(turn, turn);
        }
    });
    assert_eq!(busy.open().rows(&busy.sheet).unwrap().len(), 300);
}

#[test]
fn the_log_of_one_person_typing_stays_short() {
    let busy = Busy::new();
    for turn in 1..=1500 {
        busy.set(turn % 7 + 1, turn);
    }
    let log = busy.dir.path().join(format!("{}.db-wal", busy.book));
    assert!(fs::metadata(log).unwrap().len() < 2 * 1024 * 1024);
}

#[test]
fn a_reader_does_not_wait_for_a_writer() {
    let busy = Busy::new();
    busy.set(1, 1);
    let mut writer = busy.open();
    let change = writer.change().unwrap();
    let start = std::time::Instant::now();
    assert_eq!(busy.open().rows(&busy.sheet).unwrap().len(), 1);
    assert!(start.elapsed().as_secs() < 2);
    drop(change);
}
