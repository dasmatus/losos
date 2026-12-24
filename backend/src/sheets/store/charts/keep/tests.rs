use super::super::super::{create_workbook, FieldKind, Store};
use super::ChartLimit;
use serde_json::{json, Value};

/// A workbook with two sheets of one number column each.
struct Book {
    _dir: tempfile::TempDir,
    store: Store,
    sheets: [(String, String); 2],
}

impl Book {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let book = create_workbook(dir.path(), "Charts").unwrap();
        let mut store = Store::open(dir.path(), &book.id).unwrap();
        let sheets = ["One", "Two"].map(|name| {
            let sheet = store.create_sheet(name).unwrap().id;
            let field = store.add_field(&sheet, "Qty", FieldKind::Number).unwrap();
            (sheet, field.id)
        });
        Self {
            _dir: dir,
            store,
            sheets,
        }
    }

    fn put(&mut self, sheet: usize, id: Option<&str>, title: &str) -> Result<Value, String> {
        let (sheet, field) = &self.sheets[sheet];
        let chart = json!({
            "id": id, "type": "bar", "title": title,
            "range": { "startRow": 1, "endRow": 2, "fields": [field] },
        });
        self.store.set_chart(sheet, &chart)
    }

    fn titles(&self, sheet: usize) -> Vec<Value> {
        let charts = self.store.charts(&self.sheets[sheet].0).unwrap();
        charts.iter().map(|chart| chart["title"].clone()).collect()
    }
}

#[test]
fn a_chosen_id_counts_against_the_limit() {
    let mut book = Book::new();
    let most = ChartLimit::PerSheet as usize;
    for number in 0..most {
        book.put(0, Some(&format!("{number:016x}")), "kept")
            .unwrap();
    }
    assert!(book.put(0, Some("ffffffffffffffff"), "extra").is_err());
    assert!(book.put(0, None, "extra").is_err());
    assert_eq!(book.titles(0).len(), most);
    // A full sheet's own charts can still be changed, and one that was
    // removed can come back under its id.
    let first = "0000000000000000";
    book.put(0, Some(first), "changed").unwrap();
    assert_eq!(book.titles(0)[0], "changed");
    let sheet = book.sheets[0].0.clone();
    book.store.remove_chart(&sheet, first).unwrap();
    book.put(0, Some(first), "back").unwrap();
    assert_eq!(book.titles(0).len(), most);
}

#[test]
fn an_id_cannot_take_another_sheets_chart() {
    let mut book = Book::new();
    let made = book.put(0, None, "mine").unwrap();
    assert!(book.put(1, made["id"].as_str(), "taken").is_err());
    assert_eq!(book.titles(0), ["mine"]);
    assert_eq!(book.titles(1), [] as [Value; 0]);
}
