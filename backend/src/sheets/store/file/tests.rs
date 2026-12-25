//! Workbooks an older box made, opened by this one.

use super::super::{create_workbook, FieldKind, Store, Workbook};
use super::WorkbookFile;
use serde_json::json;
use std::fs;
use std::path::Path;

/// A workbook as `SQLite` writes it, with its log not yet folded in.
struct OldBox {
    dir: tempfile::TempDir,
}

impl OldBox {
    fn id() -> &'static str {
        "00000000000000aa"
    }

    fn sheet() -> &'static str {
        "00000000000000bb"
    }

    /// Copies the files while the old program still has them open, which
    /// is what a power cut leaves.
    fn after_a_power_cut() -> Self {
        let made = tempfile::tempdir().unwrap();
        let name = format!("{}.db", Self::id());
        let conn = rusqlite::Connection::open(made.path().join(&name)).unwrap();
        conn.execute_batch(include_str!("old-workbook.sql"))
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        for tail in ["", "-wal"] {
            let file = format!("{name}{tail}");
            fs::copy(made.path().join(&file), dir.path().join(&file)).unwrap();
        }
        assert!(
            fs::metadata(dir.path().join(format!("{name}-wal")))
                .unwrap()
                .len()
                > 0
        );
        Self { dir }
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }
}

#[test]
fn an_old_workbook_keeps_everything_and_takes_changes() {
    let old = OldBox::after_a_power_cut();
    let books = Workbook::all(old.root()).unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].name, "Household budget");

    let mut store = Store::open(old.root(), OldBox::id()).unwrap();
    let rows = store.rows(OldBox::sheet()).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["cells"]["Item"]["value"], json!("Nájom 🏠"));
    assert_eq!(rows[0]["cells"]["c2"]["value"], json!(25.0));
    assert_eq!(rows[0]["cells"]["c0"]["style"], json!({ "bold": true }));

    let qty = store.fields(OldBox::sheet()).unwrap()[1].id.clone();
    store.set_cell(OldBox::sheet(), 1, &qty, &json!(4)).unwrap();
    store.shift_row(OldBox::sheet(), 1, true).unwrap();
    store
        .add_field(OldBox::sheet(), "Note", FieldKind::Text)
        .unwrap();
    drop(store);
    let store = Store::open(old.root(), OldBox::id()).unwrap();
    let rows = store.rows(OldBox::sheet()).unwrap();
    assert_eq!(rows[0]["_row"], json!(2));
    assert_eq!(rows[0]["cells"]["c2"]["value"], json!(50.0));
}

#[test]
fn the_old_file_is_kept_as_it_was() {
    let old = OldBox::after_a_power_cut();
    drop(Store::open(old.root(), OldBox::id()).unwrap());
    let kept = old.root().join(format!("{}.db.before-turso", OldBox::id()));
    let conn = rusqlite::Connection::open(kept).unwrap();
    let name: String = conn
        .query_row("SELECT name FROM sheets_list", [], |row| row.get(0))
        .unwrap();
    assert_eq!(name, "Costs");
}

#[test]
fn a_broken_workbook_does_not_hide_the_others() {
    let dir = tempfile::tempdir().unwrap();
    create_workbook(dir.path(), "Good").unwrap();
    let broken = dir.path().join("00000000000000cc.db");
    fs::write(&broken, b"SQLite format 3\0 and then nothing").unwrap();
    let names: Vec<String> = Workbook::all(dir.path())
        .unwrap()
        .into_iter()
        .map(|book| book.name)
        .collect();
    assert_eq!(names, ["00000000000000cc", "Good"]);
    assert_eq!(
        fs::read(&broken).unwrap(),
        b"SQLite format 3\0 and then nothing"
    );
}

#[test]
fn an_import_the_engine_refuses_leaves_no_workbook() {
    let made = tempfile::tempdir().unwrap();
    let source = made.path().join("shrinking.db");
    let conn = rusqlite::Connection::open(&source).unwrap();
    conn.execute_batch("PRAGMA auto_vacuum = FULL; CREATE TABLE kept (note TEXT);")
        .unwrap();
    drop(conn);
    let dir = tempfile::tempdir().unwrap();
    let file = || WorkbookFile::of(dir.path(), OldBox::id()).unwrap();
    assert!(file().install(&fs::read(&source).unwrap()).is_err());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    let broken = b"SQLite format 3\0 and then nothing";
    assert!(file().install(broken).is_err());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn an_export_holds_the_last_edit_and_opens_in_sqlite() {
    let old = OldBox::after_a_power_cut();
    let mut store = Store::open(old.root(), OldBox::id()).unwrap();
    store.create_sheet("Just now").unwrap();
    let out = tempfile::tempdir().unwrap();
    let copy = out.path().join("export.db");
    fs::write(&copy, store.to_bytes().unwrap()).unwrap();
    let conn = rusqlite::Connection::open(copy).unwrap();
    let last: String = conn
        .query_row(
            "SELECT name FROM sheets_list ORDER BY rowid DESC",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(last, "Just now");
}

#[test]
fn many_writers_of_one_workbook_all_get_their_turn() {
    let dir = tempfile::tempdir().unwrap();
    let book = create_workbook(dir.path(), "Busy").unwrap();
    let mut store = Store::open(dir.path(), &book.id).unwrap();
    let sheet = store.create_sheet("One").unwrap().id;
    let field = store
        .add_field(&sheet, "Qty", FieldKind::Number)
        .unwrap()
        .id;
    drop(store);
    std::thread::scope(|scope| {
        for writer in 0..8_u64 {
            let (root, book, sheet, field) = (dir.path(), &book.id, &sheet, &field);
            scope.spawn(move || {
                for turn in 0..10 {
                    let mut store = Store::open(root, book).unwrap();
                    let row = writer * 10 + turn + 1;
                    store.set_cell(sheet, row, field, &json!(row)).unwrap();
                }
            });
        }
    });
    let store = Store::open(dir.path(), &book.id).unwrap();
    assert_eq!(store.rows(&sheet).unwrap().len(), 80);
}
