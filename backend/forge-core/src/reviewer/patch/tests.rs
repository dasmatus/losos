use super::hunk::Line;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use super::{File, FileKind, Hunk, Kind, Piece};

fn patch() -> &'static str {
    "\
diff --git a/src/a.rs b/src/a.rs
index 1111111..2222222 100644
--- a/src/a.rs
+++ b/src/a.rs
@@ -12,7 +12,6 @@ impl Store {
     /// Every user.
     pub fn find(&self) {
-        let a = 1;
-        let b = 2;
+        let a = 3;
         go(a);
     }

@@ -40,3 +39,5 @@ fn tail() {
     x();
+    y();
+    z();
 }
\\ No newline at end of file
"
}

#[test]
fn lines_carry_the_head_numbers_and_removed_lines_none() {
    let hunks = Hunk::parse(patch());
    assert_eq!(hunks.len(), 2);
    let first = hunks[0].lines();
    assert_eq!(first[0].number(), Some(12));
    assert_eq!(first[2].kind(), Kind::Removed);
    assert_eq!(first[2].number(), None);
    assert_eq!(first[4].kind(), Kind::Added);
    assert_eq!(first[4].number(), Some(14));
    assert_eq!(*first[4].text(), "        let a = 3;");
    assert_eq!(first[5].number(), Some(15));
    let second = hunks[1].lines();
    assert_eq!(second[1].number(), Some(40));
    assert_eq!(second[2].number(), Some(41));
    assert_eq!(second.len(), 4, "the no-newline marker is not a line");
}

#[test]
fn a_hunk_that_only_removes_is_nothing_to_review() {
    let hunks = Hunk::parse("@@ -1,2 +1,1 @@\n a\n-b\n");
    assert_eq!(hunks, [] as [Hunk; 0]);
}

#[test]
fn the_model_sees_numbers_marks_and_a_gap_between_hunks() {
    let pieces = Piece::cut(&Hunk::parse(patch()), 100);
    assert_eq!(pieces.len(), 1);
    let shown = pieces[0].render();
    assert!(shown.contains("   14 +         let a = 3;"), "{shown}");
    assert!(shown.contains("      -         let a = 1;"), "{shown}");
    assert!(shown.contains("   17\n\n   39       x();"), "{shown}");
}

#[test]
fn long_hunks_are_cut_with_some_context_and_pieces_stay_small() {
    let mut long = String::from("@@ -1,0 +1,50 @@\n");
    for i in 0..50 {
        let _ = writeln!(long, "+line {i}");
    }
    let all = Piece::cut(&Hunk::parse(&long), 20);
    assert!(all.iter().all(|p| p.lines().len() <= 20));
    assert_eq!(all[0].lines()[0].number(), Some(1));
    assert_eq!(
        all[1].lines()[0].number(),
        Some(18),
        "three lines before it"
    );
    let added: BTreeSet<u32> = all
        .iter()
        .flat_map(|p| p.lines().iter().filter_map(Line::number))
        .collect();
    assert_eq!(added.len(), 50, "every line is shown");
}

#[test]
fn small_hunks_share_a_piece_until_it_is_full() {
    let patch = "@@ -1,3 +1,4 @@\n a\n+b\n c\n d\n@@ -10,3 +11,4 @@\n e\n+f\n g\n h\n@@ -20,3 +22,4 @@\n i\n+j\n k\n l\n";
    assert_eq!(Piece::cut(&Hunk::parse(patch), 12).len(), 1);
    assert_eq!(Piece::cut(&Hunk::parse(patch), 8).len(), 2);
}

#[test]
fn a_whole_diff_is_cut_into_files() {
    let diff = format!(
            "{}diff --git a/old.txt b/old.txt\ndeleted file mode 100644\n--- a/old.txt\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\ndiff --git a/i.png b/i.png\nBinary files a/i.png and b/i.png differ\n",
    patch()
        );
    let all = File::all(&diff);
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].path().as_deref(), Some("src/a.rs"));
    assert!(all[0].patch().starts_with("@@ -12,7"));
    assert_eq!(Hunk::parse(all[0].patch()).len(), 2);
    assert_eq!(*all[1].path(), None);
    assert!(all[2].binary());
}

#[test]
fn languages_and_files_left_alone() {
    assert_eq!(FileKind::language("backend/src/main.rs"), "Rust");
    assert_eq!(FileKind::language("x/Dockerfile"), "Dockerfile");
    assert_eq!(FileKind::language("a/b.tsx"), "TypeScript (React)");
    assert_eq!(FileKind::language("README"), "code");
    assert!(FileKind::skipped("backend/Cargo.lock"));
    assert!(FileKind::skipped("web/node_modules/x/index.js"));
    assert!(FileKind::skipped("assets/app.min.js"));
    assert!(!FileKind::skipped("src/lock.rs"));
}

#[test]
fn the_whole_file_is_read_only_where_a_check_needs_it() {
    let diff = "diff --git a/a.tsx b/a.tsx\n+++ b/a.tsx\ndiff --git a/a.rs b/a.rs\n+++ b/a.rs\ndiff --git a/b.js b/b.js\n+++ /dev/null\n";
    let wanted: Vec<Option<String>> = File::all(diff)
        .iter()
        .map(|file| file.wants_head().map(String::from))
        .collect();
    assert_eq!(wanted, [Some(String::from("a.tsx")), None, None]);
}
