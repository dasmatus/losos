use super::*;

fn file(patch: &str) -> FileDiff {
    FileDiff {
        path: "a.txt".into(),
        old_path: None,
        status: "modified",
        additions: 0,
        deletions: 0,
        binary: false,
        patch: Some(patch.into()),
        too_large: false,
    }
}

#[test]
fn only_lines_the_diff_shows_take_comments() {
    let f = [file(
        "@@ -3,3 +3,4 @@ fn\n one\n-two\n+zwei\n+drei\n three\n",
    )];
    // Context: old 3 / new 3.
    assert!(commentable(&f, "a.txt", Side::New, 3));
    assert!(commentable(&f, "a.txt", Side::Old, 3));
    // The removed line is old 4, the two added are new 4 and 5.
    assert!(commentable(&f, "a.txt", Side::Old, 4));
    assert!(commentable(&f, "a.txt", Side::New, 4));
    assert!(commentable(&f, "a.txt", Side::New, 5));
    // Trailing context: old 5 / new 6.
    assert!(commentable(&f, "a.txt", Side::New, 6));
    assert!(!commentable(&f, "a.txt", Side::New, 7));
    assert!(!commentable(&f, "a.txt", Side::Old, 1));
    assert!(!commentable(&f, "b.txt", Side::New, 3));
}
