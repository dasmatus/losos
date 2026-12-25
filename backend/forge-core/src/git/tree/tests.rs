use super::TreeEntry;

#[test]
fn folders_come_first_and_case_does_not_count() {
    let out = "100644 blob aa       5\tb.md\x00100644 blob bb      12\tA.md\x00\
                   040000 tree cc       -\tsrc\x00120000 blob dd       3\tlink\x00\
                   160000 commit ee       -\tsub\x00";
    let list = TreeEntry::parse_list(out, "docs");
    let seen: alloc::vec::Vec<(&str, &str)> = list
        .iter()
        .map(|entry| (&*entry.path, entry.kind))
        .collect();
    assert_eq!(
        seen,
        [
            ("docs/src", "tree"),
            ("docs/A.md", "blob"),
            ("docs/b.md", "blob"),
            ("docs/link", "link"),
            ("docs/sub", "commit"),
        ]
    );
    assert_eq!((list[0].size, list[1].size), (None, Some(12)));
    assert_eq!(TreeEntry::parse_list(out, "")[0].path, "src");
}

#[test]
fn only_real_files_are_listed_with_their_size() {
    let out = "100644 blob aa       5\ta/b.md\x00120000 blob dd       3\tlink\x00\
                   160000 commit ee       -\tsub\x00";
    assert_eq!(
        TreeEntry::parse_files(out),
        [("a/b.md".into(), "aa".into(), 5)]
    );
}

#[test]
fn a_path_has_a_spec_and_a_folder() {
    assert_eq!(TreeEntry::spec("ab", ""), "ab^{tree}");
    assert_eq!(TreeEntry::spec("ab", "a/b"), "ab:a/b");
    assert_eq!(TreeEntry::folder("a/b/c.md"), "a/b");
    assert_eq!(TreeEntry::folder("c.md"), "");
}
