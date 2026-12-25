use super::{DiffPart, FileDiff, PatchLimit};
use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

#[test]
fn a_diff_is_put_together_from_three_answers() {
    let files = FileDiff::from_git(
        "M\0a.txt\0R100\0old.md\0new.md\0A\0pic.png\0",
        "2\t1\ta.txt\x000\t0\t\0old.md\0new.md\0-\t-\tpic.png\0",
        "diff --git a/a.txt b/a.txt\nindex 1..2 100644\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1,2 @@\n-one\n+two\n+three\n\
         diff --git a/old.md b/new.md\nsimilarity index 100%\nrename from old.md\nrename to new.md\n\
         diff --git a/pic.png b/pic.png\nBinary files differ\n",
    );
    assert_eq!(files.len(), 3);
    assert_eq!((files[0].additions, files[0].deletions), (2, 1));
    assert_eq!(files[0].status, "modified");
    assert_eq!(
        files[0].patch.as_deref(),
        Some("@@ -1 +1,2 @@\n-one\n+two\n+three\n")
    );
    assert_eq!(files[1].status, "renamed");
    assert_eq!(files[1].old_path.as_deref(), Some("old.md"));
    assert_eq!((&files[1].patch, files[1].binary), (&None, false));
    assert!(files[2].binary && files[2].patch.is_none() && !files[2].too_large);
    assert_eq!(FileDiff::from_git("", "", "").len(), 0);
}

#[test]
fn a_large_patch_is_left_out() {
    let long = "+x\n".repeat(PatchLimit::File.bytes() / 3 + 1);
    let one = |name: &str, body: &str| {
        format!("diff --git a/{name} b/{name}\n+++ b/{name}\n@@ -0,0 +1 @@\n{body}")
    };
    let patch = format!("{}{}", one("big", &long), one("small", "+y\n"));
    let files = FileDiff::from_git("A\0big\0A\0small\0", "9\t0\tbig\x001\t0\tsmall\0", &patch);
    assert!(files[0].too_large && files[0].patch.is_none());
    assert!(!files[1].too_large && files[1].patch.is_some());
}

#[test]
fn a_whole_diff_has_a_limit_too() {
    let body = "+x\n".repeat(80_000);
    let (mut names, mut counts, mut patch) = (String::new(), String::new(), String::new());
    for name in "abcdefghij".chars() {
        write!(names, "A\0{name}\0").unwrap();
        write!(counts, "1\t0\t{name}\0").unwrap();
        write!(
            patch,
            "diff --git a/{name} b/{name}\n+++ b/{name}\n@@ -0,0 +1 @@\n{body}"
        )
        .unwrap();
    }
    let files = FileDiff::from_git(&names, &counts, &patch);
    assert_eq!(files.iter().filter(|file| file.patch.is_some()).count(), 8);
    assert!(files[9].too_large);
}

#[test]
fn patches_that_do_not_line_up_are_dropped() {
    let files = FileDiff::from_git(
        "M\0a\0M\0b\0",
        "1\t1\ta\x001\t1\tb\0",
        "diff --git a/a b/a\n--- a/a\n@@ -1 +1 @@\n-x\n+y\n",
    );
    assert!(files
        .iter()
        .all(|file| file.too_large && file.patch.is_none()));
}

#[test]
fn every_part_asks_about_the_same_two_commits() {
    for part in [DiffPart::Names, DiffPart::Counts, DiffPart::Patch] {
        let args = part.args("aa", "bb");
        assert_eq!(args[args.len() - 3..], ["aa", "bb", "--"]);
    }
    assert_eq!(DiffPart::Names.args("aa", "bb")[3], "--name-status");
}
