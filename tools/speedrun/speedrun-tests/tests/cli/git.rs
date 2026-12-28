//! Git interop: import, export and push-git.

use crate::common::*;
use std::fs;

use tear_pbt::prelude::*;

#[tear_pbt::test(runs = 6)]
fn git_history_survives_import_and_export() {
    let branch = gens::constant_from([
        "feature/x".to_string(),
        "fix-1".to_string(),
        "a/b/c".to_string(),
    ]);
    let body = gens::alphanumeric().min_len(1).max_len(12);
    property(
        (branch, body.clone(), body),
        |_cx, (branch, first, edit)| {
            assume!(first != edit);
            let dir = TempDir::new("git");
            let src = dir.value().join("src");
            git_repo(&src);
            write(&src.join("dir/f.txt"), format!("{first}\n"));
            git(&["add", "-A"], &src);
            git(&["commit", "-qm", "initial"], &src);
            git(&["checkout", "-qb", &branch], &src);
            write(&src.join("feat.txt"), "feature\n");
            git(&["add", "-A"], &src);
            git(&["commit", "-qm", "feature work"], &src);
            git(&["checkout", "-q", "main"], &src);

            let work = dir.value().join("work");
            fs::create_dir_all(&work).unwrap();
            ok(&work, &["init"]);
            ok(&work, &["import-git", s(&src)]);
            prop_assert_eq!(read(&work.join("dir/f.txt")), format!("{first}\n"));
            let ws = ok(&work, &["workspace", "list"]);
            prop_assert!(ws.lines().count() >= 2, "a workspace per branch: {ws}");

            write(&work.join("dir/f.txt"), format!("{edit}\n"));
            ok(&work, &["status"]);
            let bare = dir.value().join("exported.git");
            ok(&work, &["export-git", s(&bare)]);
            let branches = git(&["branch", "--format=%(refname:short)"], &bare);
            prop_assert!(branches.lines().any(|b| b == branch), "{branches}");
            prop_assert_eq!(git(&["show", "main:dir/f.txt"], &bare), format!("{edit}\n"));
            prop_assert_eq!(
                git(&["show", &format!("{branch}:feat.txt")], &bare),
                "feature\n"
            );

            // A fresh export's HEAD names main, so a plain clone checks out.
            let clone = dir.value().join("cloned");
            git(&["clone", "-q", s(&bare), s(&clone)], dir.value());
            prop_assert_eq!(read(&clone.join("dir/f.txt")), format!("{edit}\n"));
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 3)]
fn gitlinks_keep_their_submodule_sha() {
    property(gens::alphanumeric().min_len(1).max_len(12), |_cx, code| {
        let dir = TempDir::new("gitlink");
        let sub_src = dir.value().join("sub-src");
        git_repo(&sub_src);
        write(&sub_src.join("code.txt"), format!("{code}\n"));
        git(&["add", "-A"], &sub_src);
        git(&["commit", "-qm", "sub initial"], &sub_src);
        let sub_head = git(&["rev-parse", "HEAD"], &sub_src).trim().to_string();

        let src = dir.value().join("src");
        git_repo(&src);
        write(&src.join("top.txt"), "top\n");
        git(&["add", "-A"], &src);
        git(&["commit", "-qm", "initial"], &src);
        git(
            &[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                "-q",
                s(&sub_src),
                "sub",
            ],
            &src,
        );
        git(&["commit", "-qm", "add submodule"], &src);

        let work = dir.value().join("work");
        fs::create_dir_all(&work).unwrap();
        ok(&work, &["init"]);
        ok(&work, &["import-git", s(&src)]);
        prop_assert!(work.join(".gitmodules").exists());
        prop_assert!(
            work.join("sub").is_dir(),
            "a gitlink checks out as a directory"
        );

        let bare = dir.value().join("exported.git");
        ok(&work, &["export-git", s(&bare)]);
        let listing = git(&["ls-tree", "main"], &bare);
        prop_assert!(
            listing.contains(&format!("160000 commit {sub_head}\tsub")),
            "{listing}"
        );
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 4)]
fn tracked_but_ignored_files_survive_import_and_edits() {
    let name = gens::alphanumeric().min_len(1).max_len(8);
    property((name.clone(), name), |_cx, (file, folder)| {
        assume!(file != folder);
        let tracked = format!("{file}.txt");
        let dir = TempDir::new("tracked-ignored");
        let src = dir.value().join("src");
        git_repo(&src);
        write(&src.join(".gitignore"), format!("{tracked}\n{folder}/\n"));
        write(&src.join(&tracked), "force-added\n");
        write(
            &src.join(format!("{folder}/kept.txt")),
            "also force-added\n",
        );
        write(&src.join("normal.txt"), "normal\n");
        git(&["add", "-f", "."], &src);
        git(&["commit", "-qm", "initial"], &src);

        let work = dir.value().join("work");
        fs::create_dir_all(&work).unwrap();
        ok(&work, &["init"]);
        ok(&work, &["import-git", s(&src)]);
        prop_assert_eq!(read(&work.join(&tracked)), "force-added\n");
        // Status does not snapshot tracked-but-ignored files away.
        let out = ok(&work, &["status"]);
        prop_assert!(out.contains("clean") && !out.contains("deleted"), "{out}");
        // Editing one is a plain modification.
        write(&work.join(&tracked), "edited\n");
        let out = ok(&work, &["status"]);
        prop_assert!(out.contains(&format!("modified {tracked}")), "{out}");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
