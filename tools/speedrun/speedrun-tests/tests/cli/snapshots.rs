//! Snapshots record what a fresh scan records, and log reads them
//! back the same way.

use crate::common::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tear_pbt::prelude::*;

/// Paths that take turns being a file and a directory.
pub(crate) enum Shapes {}

impl Shapes {
    pub(crate) fn all() -> [&'static str; 6] {
        ["a", "a/b", "a/c/d", "a-b", "x/y", "x"]
    }
}

/// Make `rel` a file under `root`, clearing a file or directory that
/// stands in its way.
pub(crate) fn put_file(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    let mut at = root.to_path_buf();
    for part in Path::new(rel).parent().into_iter().flat_map(|p| p.iter()) {
        at = at.join(part);
        if at.is_file() {
            fs::remove_file(&at).unwrap();
        }
    }
    if path.is_dir() {
        fs::remove_dir_all(&path).unwrap();
    }
    write(&path, body);
}

pub(crate) fn copy_worktree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        if entry.file_name() == ".speedrun" {
            continue;
        }
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_worktree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// The tree a workspace's head records, read back through git.
pub(crate) fn recorded_tree(work: &Path, bare: &Path) -> String {
    ok(work, &["export-git", s(bare)]);
    git(&["rev-parse", "refs/heads/main^{tree}"], bare)
}

#[tear_pbt::test(runs = 12)]
fn every_snapshot_records_what_a_fresh_scan_records() {
    // Edits right after the last scan, of the same size, with paths
    // swapping between file and directory and exec bits flipping: the
    // stat cache, its recorded tree and the file-level tree update
    // must give the tree a repository that never saw the history gives.
    let step = gens::tuple((
        gens::usize_range(0..=Shapes::all().len() - 1),
        gens::u8_range(0..=3),
    ));
    property(gens::vec(step, 1..=6), |_cx, steps| {
        let dir = TempDir::new("fresh");
        let w = dir.0.join("w");
        fs::create_dir_all(&w).unwrap();
        ok(&w, &["init"]);
        for (i, (shape, what)) in steps.iter().enumerate() {
            let rel = Shapes::all()[*shape];
            let path = w.join(rel);
            match what {
                0 if path.is_dir() => fs::remove_dir_all(&path).unwrap(),
                0 if path.is_file() => fs::remove_file(&path).unwrap(),
                0 => {}
                1 => put_file(&w, rel, &format!("A{i:03}\n")),
                2 => put_file(&w, rel, &format!("B{i:03}\n")),
                _ if path.is_file() => {
                    let mode = fs::metadata(&path).unwrap().permissions().mode();
                    fs::set_permissions(&path, fs::Permissions::from_mode(mode ^ 0o111)).unwrap();
                }
                _ => put_file(&w, rel, &format!("A{i:03}\n")),
            }
            ok(&w, &["status"]);
            let fresh = dir.0.join(format!("fresh{i}"));
            copy_worktree(&w, &fresh);
            ok(&fresh, &["init"]);
            if ok(&fresh, &["snapshot"]).contains("nothing to snapshot") {
                continue;
            }
            prop_assert_eq!(
                recorded_tree(&w, &dir.0.join(format!("w{i}.git"))),
                recorded_tree(&fresh, &dir.0.join(format!("f{i}.git"))),
                "after step {i}"
            );
        }
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 8)]
fn log_prints_the_same_whatever_its_read_ahead_hint_says() {
    // `log-hint` only says which files to read early: missing, stale,
    // from another branch of history or garbage, the output is the walk's.
    let hint = gens::u8_range(0..=3);
    property(
        (gens::usize_range(1..=5), gens::usize_range(1..=5), hint),
        |_cx, (first, more, kind)| {
            let dir = TempDir::new("loghint");
            let w = dir.0.join("w");
            fs::create_dir_all(&w).unwrap();
            ok(&w, &["init"]);
            for i in 0..first {
                put_file(&w, "f", &format!("one {i}\n"));
                ok(&w, &["snapshot"]);
            }
            ok(&w, &["log"]);
            let path = w.join(".speedrun/workspaces/main/log-hint");
            let stale = fs::read(&path).unwrap();
            for i in 0..more {
                put_file(&w, "f", &format!("two {i}\n"));
                ok(&w, &["snapshot"]);
            }
            let _ = fs::remove_file(&path);
            let want = ok(&w, &["log"]);
            match kind {
                0 => {
                    let _ = fs::remove_file(&path);
                }
                1 => fs::write(&path, &stale).unwrap(),
                2 => fs::write(&path, "not an id\n\u{0}\u{1}garbage").unwrap(),
                _ => fs::write(&path, format!("{}\n", "ab".repeat(32))).unwrap(),
            }
            prop_assert_eq!(ok(&w, &["log"]), want.clone());
            prop_assert!(ok(&w, &["log", "--limit", "2"]).lines().count() <= 4);
            prop_assert_eq!(ok(&w, &["log"]), want);
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
