use super::{Table, Val, Xlsx};
use alloc::vec;

#[test]
fn a_sheet_is_written_with_its_references() {
    let rows = vec![
        vec![Val::Text("Qty".into()), Val::Text("Done".into())],
        vec![Val::Num(3.0), Val::Bool(true)],
    ];
    let name = "Data".into();
    let members = Xlsx::members(&[Table::new(name, rows)]);
    assert_eq!(members.len(), 6);
    assert!(members[2]
        .contents()
        .contains("name=\"Data\" sheetId=\"1\""));
    assert_eq!(*members[5].name(), "xl/worksheets/sheet1.xml");
    let sheet = members[5].contents();
    assert!(sheet.contains("<c r=\"A2\"><v>3</v></c><c r=\"B2\" t=\"b\"><v>1</v></c>"));
}
