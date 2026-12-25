use super::super::{create_workbook, FieldKind, Store};
use serde_json::json;

#[test]
fn an_export_marks_headers_and_text_but_not_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let book = create_workbook(dir.path(), "Budget").unwrap();
    let mut store = Store::open(dir.path(), &book.id).unwrap();
    let sheet = store.create_sheet("Data").unwrap().id;
    let mut field = |name: &str, kind| store.add_field(&sheet, name, kind).unwrap().id;
    let (note, sum, double) = (
        field("=cmd", FieldKind::Text),
        field("Qty", FieldKind::Number),
        field("Double", FieldKind::Formula),
    );
    for (id, value) in [
        (&note, json!("=1+1")),
        (&sum, json!(-5)),
        (&double, json!("=Qty*2")),
    ] {
        store.set_cell(&sheet, 2, id, &value).unwrap();
    }
    assert_eq!(
        store.csv(&sheet).unwrap(),
        "'=cmd,Qty,Double\n'=1+1,-5.0,-10.0\n"
    );
}
