use super::Edit;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use similar::TextDiff;

fn edits(old: &str, new: &str) -> Vec<Edit> {
    Edit::of(&TextDiff::from_lines(old, new))
}

/// `old` with `edits` applied.
fn apply(old: &str, edits: &[Edit]) -> String {
    let mut units: Vec<u16> = old.encode_utf16().collect();
    for e in edits.iter().rev() {
        let at = e.at as usize;
        let end = at + e.delete as usize;
        units.splice(at..end, e.insert.encode_utf16());
    }
    String::from_utf16_lossy(&units)
}

#[test]
fn unchanged_text_has_no_edits() {
    assert_eq!(edits("a\nb\n", "a\nb\n"), [] as [Edit; 0]);
}

#[test]
fn only_the_changed_line_is_touched() {
    let old = "one\ntwo\nthree\n";
    let new = "one\n2\nthree\n";
    let e = edits(old, new);
    assert_eq!(
        e,
        vec![Edit {
            at: 4,
            delete: 4,
            insert: "2\n".into()
        }]
    );
    assert_eq!(apply(old, &e), new);
}

#[test]
fn two_distant_changes_stay_two_edits() {
    let old = "a\nb\nc\nd\ne\n";
    let new = "A\nb\nc\nd\nE\n";
    let e = edits(old, new);
    assert_eq!(e.len(), 2);
    assert_eq!(apply(old, &e), new);
}

#[test]
fn positions_count_utf16_units() {
    // An emoji is two UTF-16 units and four UTF-8 bytes.
    let old = "🐟 fish\nline\n";
    let new = "🐟 fish\nnew line\n";
    let e = edits(old, new);
    assert_eq!(e[0].at, 8);
    assert_eq!(apply(old, &e), new);
}

#[test]
fn inserts_deletes_and_missing_final_newline() {
    for (old, new) in [
        ("", "hello"),
        ("hello", ""),
        ("a\nb", "a\nb\nc"),
        ("x\ny\nz\n", "y\n"),
        ("same", "same\n"),
        ("č\nš\n", "š\nč\n"),
    ] {
        assert_eq!(apply(old, &edits(old, new)), new, "{old:?} -> {new:?}");
    }
}
