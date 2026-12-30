//! Files of which only the name, the mode or the kind changed.

use super::{FileDiff, ModeChange};
use alloc::vec::Vec;

#[test]
fn a_rename_and_a_mode_alone_say_so() {
    let files = FileDiff::from_git(
        "R100\0old.png\0new.png\0M\0run.sh\0M\0stop.sh\0A\0empty\0",
        "-\t-\t\0old.png\0new.png\x000\t0\trun.sh\x001\t1\tstop.sh\x000\t0\tempty\0",
        "diff --git a/old.png b/new.png\nsimilarity index 100%\nrename from old.png\nrename to new.png\n\
         diff --git a/run.sh b/run.sh\nold mode 100644\nnew mode 100755\n\
         diff --git a/stop.sh b/stop.sh\nold mode 100755\nnew mode 100644\nindex 1..2\n--- a/stop.sh\n+++ b/stop.sh\n@@ -1 +1 @@\n-a\n+b\n\
         diff --git a/empty b/empty\nnew file mode 100644\nindex 0..e\n",
    );
    let told: Vec<_> = files
        .iter()
        .map(|file| (file.path.as_str(), file.same_content, file.mode_change))
        .collect();
    assert_eq!(
        told,
        [
            ("new.png", true, None),
            ("run.sh", true, Some(ModeChange::Executable)),
            ("stop.sh", false, Some(ModeChange::NotExecutable)),
            ("empty", false, None),
        ]
    );
}

#[test]
fn a_file_with_nothing_changed_is_left_out() {
    let files = FileDiff::from_git(
        "M\0same.txt\0M\0a.txt\0",
        "0\t0\tsame.txt\x001\t1\ta.txt\0",
        "diff --git a/same.txt b/same.txt\n\
         diff --git a/a.txt b/a.txt\nindex 1..2 100644\n--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-a\n+b\n",
    );
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "a.txt");
}

#[test]
fn a_file_turned_link_keeps_the_others_patches() {
    let files = FileDiff::from_git(
        "T\0a\0M\0b\0",
        "1\t1\ta\x001\t1\tb\0",
        "diff --git a/a b/a\ndeleted file mode 100644\nindex 1..0\n--- a/a\n+++ /dev/null\n@@ -1 +0,0 @@\n-text\n\
         diff --git a/a b/a\nnew file mode 120000\nindex 0..2\n--- /dev/null\n+++ b/a\n@@ -0,0 +1 @@\n+b\n\\ No newline at end of file\n\
         diff --git a/b b/b\nindex 1..2 100644\n--- a/b\n+++ b/b\n@@ -1 +1 @@\n-x\n+y\n",
    );
    assert_eq!(
        files[0].patch.as_deref(),
        Some("@@ -1 +0,0 @@\n-text\n@@ -0,0 +1 @@\n+b\n\\ No newline at end of file\n")
    );
    assert_eq!(files[1].patch.as_deref(), Some("@@ -1 +1 @@\n-x\n+y\n"));
}
