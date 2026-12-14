//! Workspaces, merges and conflicts.

use crate::common::*;
use std::path::PathBuf;

use tear_pbt::prelude::*;

#[tear_pbt::test(runs = 12)]
fn disjoint_edits_in_two_workspaces_merge() {
    property(
        (
            gens::usize_range(3..=8),
            gens::usize_range(0..=7),
            gens::usize_range(0..=7),
        ),
        |_cx, (n, i, j)| {
            assume!(i < n && j < n && i != j);
            let dir = TempDir::new("workspace");
            let base = lines(n);
            ok(&dir.0, &["init"]);
            write(&dir.0.join("f.txt"), text(&base));
            assert!(ok(&dir.0, &["status"]).contains("auto-snapshot"));

            // A linked workspace starts at the same snapshot; its edits
            // auto-commit there and nowhere else.
            let ws = PathBuf::from(ok(&dir.0, &["workspace", "new", "feature"]).trim());
            let mut feature = base.clone();
            feature[i] = "FEATURE".into();
            write(&ws.join("f.txt"), text(&feature));
            assert!(ok(&ws, &["status"]).contains("auto-snapshot"));
            prop_assert_eq!(read(&dir.0.join("f.txt")), text(&base));

            let mut main = base.clone();
            main[j] = "MAIN".into();
            write(&dir.0.join("f.txt"), text(&main));
            ok(&dir.0, &["status"]);
            prop_assert!(ok(&dir.0, &["merge", "feature"]).contains("merged"));
            let mut both = base.clone();
            both[i] = "FEATURE".into();
            both[j] = "MAIN".into();
            prop_assert_eq!(read(&dir.0.join("f.txt")), text(&both));
        },
    )
    .example((5, 0, 4))
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 10)]
fn a_conflict_waits_for_its_markers_and_abort_undoes_it() {
    property(
        (gens::usize_range(3..=8), gens::usize_range(0..=7)),
        |_cx, (n, at)| {
            assume!(at < n);
            let dir = TempDir::new("abort");
            let base = lines(n);
            ok(&dir.0, &["init"]);
            write(&dir.0.join("f.txt"), text(&base));
            ok(&dir.0, &["status"]);
            ok(&dir.0, &["workspace", "new", "feat"]);
            let feat = dir.0.join(".workspaces/feat");
            let mut theirs = base.clone();
            theirs[at] = "FEAT".into();
            write(&feat.join("f.txt"), text(&theirs));
            write(&feat.join("new.txt"), "only in feat\n");
            ok(&feat, &["status"]);
            let mut ours = base.clone();
            ours[at] = "MAIN".into();
            write(&dir.0.join("f.txt"), text(&ours));
            ok(&dir.0, &["status"]);

            prop_assert!(!run(&dir.0, &["merge", "feat"]).status.success());
            let marked = read(&dir.0.join("f.txt"));
            prop_assert!(
                marked.contains(
                    "<<<<<<< workspace 'main'\nMAIN\n=======\nFEAT\n>>>>>>> workspace 'feat'\n"
                ),
                "{marked}"
            );
            prop_assert!(
                dir.0.join("new.txt").exists(),
                "the merged part is checked out"
            );
            prop_assert!(ok(&dir.0, &["status"]).contains("conflict markers left in"));
            // A second merge waits for this one.
            prop_assert!(!run(&dir.0, &["merge", "feat"]).status.success());

            ok(&dir.0, &["merge", "--abort"]);
            prop_assert_eq!(read(&dir.0.join("f.txt")), text(&ours));
            prop_assert!(
                !dir.0.join("new.txt").exists(),
                "abort removes what the merge added"
            );
            prop_assert!(!run(&dir.0, &["merge", "--abort"]).status.success());
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
