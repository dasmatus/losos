use super::*;

fn row(kind: &'static str) -> TreeRow<'static> {
    TreeRow {
        name: "a",
        path: "src/a",
        kind,
        oid: "abc",
        size: Some(3),
    }
}

#[test]
fn one_entry_at_its_own_path_is_a_file() {
    assert!(TreeRow::is_file_at(&[row("blob")], "src/a"));
    assert!(!TreeRow::is_file_at(&[row("tree")], "src/a"));
    assert!(!TreeRow::is_file_at(&[row("blob")], "src"));
    assert!(!TreeRow::is_file_at(&[row("blob"), row("blob")], "src/a"));
    assert!(!TreeRow::is_file_at(&[], ""));
}

#[test]
fn a_folder_lists_what_each_entry_is() {
    let rows = ["tree", "blob", "link", "commit"].map(row);
    let shown = TreeRow::folder(&rows, Some("c1"), "src");
    let kinds: alloc::vec::Vec<_> = (0..4)
        .map(|i| shown["entries"][i]["type"].clone())
        .collect();
    assert_eq!(kinds, ["dir", "file", "symlink", "submodule"]);
    assert_eq!(
        TreeRow::folder(&[], None, ""),
        json!({ "type": "dir", "path": "", "commit": null, "entries": [] })
    );
}

#[test]
fn a_file_is_text_or_a_whole_small_binary() {
    let text = row("blob").file("c1", b"hey", 3);
    assert_eq!(
        (&text["text"], &text["content"]),
        (&json!("hey"), &Value::Null)
    );
    assert_eq!(text["truncated"], false);
    let binary = row("blob").file("c1", &[0, 1], 2);
    assert_eq!(binary["text"], Value::Null);
    assert_eq!(binary["content"], "AAE=");
    let cut = row("link").file("c1", &[0, 1], 9);
    assert_eq!(
        (&cut["type"], &cut["truncated"]),
        (&json!("symlink"), &json!(true))
    );
    assert_eq!(cut["content"], Value::Null);
    assert_eq!(row("blob").file("c1", &[0xff], 1)["binary"], true);
}
