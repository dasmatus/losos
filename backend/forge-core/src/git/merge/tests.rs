use super::{Ancestry, MergeTree};
use alloc::format;

#[test]
fn a_merge_names_its_tree_and_its_conflicts() {
    let tree = "ab".repeat(20);
    let clean = MergeTree::parse(0, &format!("{tree}\n"), "").unwrap();
    assert_eq!(clean.tree, tree);
    assert_eq!(clean.conflicts.len(), 0);
    let torn = MergeTree::parse(1, &format!("{tree}\na.txt\na.txt\n\nb.txt\n"), "").unwrap();
    assert_eq!(torn.conflicts, ["a.txt", "b.txt"]);
    assert_eq!(
        MergeTree::parse(128, "", "fatal: no\n").unwrap_err(),
        "git merge-tree failed: fatal: no"
    );
    assert_eq!(
        MergeTree::parse(0, "", "").unwrap_err(),
        "git merge-tree gave no tree"
    );
}

#[test]
fn an_exit_code_of_one_is_a_no() {
    assert_eq!(
        Ancestry::parse_base(0, "ab\n", "").unwrap().as_deref(),
        Some("ab")
    );
    assert_eq!(Ancestry::parse_base(1, "", "").unwrap(), None);
    assert!(Ancestry::parse_is_ancestor(0, "").unwrap());
    assert!(!Ancestry::parse_is_ancestor(1, "").unwrap());
    assert_eq!(
        Ancestry::parse_is_ancestor(128, "fatal: x\n").unwrap_err(),
        "git merge-base failed: fatal: x"
    );
}
