use super::{Ods, Table, Val};
use alloc::vec;

#[test]
fn every_kind_of_cell_is_written() {
    let rows = vec![vec![
        Val::Text("a\n<b>".into()),
        Val::Num(2.5),
        Val::Bool(true),
        Val::Empty,
    ]];
    let members = Ods::members(&[Table::new("R&D".into(), rows)]);
    assert_eq!(*members[0].name(), "mimetype");
    assert!(members[0].stored() && !members[1].stored());
    let content = members[2].contents();
    for part in [
        "table:name=\"R&amp;D\"",
        "<text:p>a</text:p><text:p>&lt;b&gt;</text:p>",
        "office:value=\"2.5\"",
        "office:boolean-value=\"true\"",
        "<table:table-cell/></table:table-row>",
    ] {
        assert!(content.contains(part), "{part}");
    }
}
