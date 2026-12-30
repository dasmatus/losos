use super::ShownLines;
use crate::git::FileDiff;
use crate::records::Side;

#[test]
fn only_lines_the_diff_shows_take_comments() {
    let files = [FileDiff::build()
        .path("a.txt".into())
        .old_path(None)
        .status("modified")
        .additions(0)
        .deletions(0)
        .binary(false)
        .patch(Some(
            "@@ -3,3 +3,4 @@ fn\n one\n-two\n+zwei\n+drei\n three\n".into(),
        ))
        .too_large(false)
        .same_content(false)
        .mode_change(None)
        .done()];
    let shown = ShownLines(&files);
    // Context: old 3 / new 3.
    assert!(shown.hold("a.txt", Side::New, 3));
    assert!(shown.hold("a.txt", Side::Old, 3));
    // The removed line is old 4, the two added are new 4 and 5.
    assert!(shown.hold("a.txt", Side::Old, 4));
    assert!(shown.hold("a.txt", Side::New, 4));
    assert!(shown.hold("a.txt", Side::New, 5));
    // Trailing context: old 5 / new 6.
    assert!(shown.hold("a.txt", Side::New, 6));
    assert!(!shown.hold("a.txt", Side::New, 7));
    assert!(!shown.hold("a.txt", Side::Old, 1));
    assert!(!shown.hold("b.txt", Side::New, 3));
}
