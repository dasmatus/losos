use super::FileChange;

#[test]
fn a_page_is_staged_or_dropped() {
    let change = FileChange {
        path: "Guides/Setup.md",
        bytes: None,
        message: "Delete Setup",
    };
    assert_eq!(change.stage_args("ab")[3], "100644,ab,Guides/Setup.md");
    assert!(change.drop_line().ends_with("0\tGuides/Setup.md\n"));
    assert_eq!(FileChange::read_args(None), ["read-tree", "--empty"]);
    assert_eq!(FileChange::read_args(Some("ab")), ["read-tree", "ab"]);
}
