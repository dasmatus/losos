//! The watcher stands in for the full walk: after any mix of edits,
//! new and deleted files and folders, renamed folders, modes and links,
//! a status through the watcher leaves nothing for a full walk to find.

use crate::common::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use tear_pbt::prelude::*;

/// A watcher started for a test's worktree, stopped when the test ends.
struct Watching<'a>(&'a Path);

impl Drop for Watching<'_> {
    fn drop(&mut self) {
        let _ = run(self.0, &["watch", "--stop"]);
    }
}

/// Worktree edits a property draws.
trait Edits {
    /// Apply edit `kind` to folder `a` and file `b`.
    fn edit(&self, kind: u8, a: usize, b: usize);

    /// `status` through the watcher; true when it read only the changes.
    fn status_through_watcher(&self) -> bool;
}

impl Edits for Path {
    fn edit(&self, kind: u8, a: usize, b: usize) {
        let dir = self.join(format!("d{a}"));
        let file = dir.join(format!("f{b}"));
        match kind {
            0 => write(&file, format!("new {a} {b}\n")),
            1 if file.exists() => {
                let mut text = fs::read(&file).unwrap();
                text.extend_from_slice(b"more\n");
                fs::write(&file, text).unwrap();
            }
            2 => {
                let _ = fs::remove_file(&file);
            }
            3 => {
                let _ = fs::remove_dir_all(&dir);
            }
            4 if dir.is_dir() => {
                let _ = fs::rename(&dir, self.join(format!("d{b}x")));
            }
            5 if file.is_file() => {
                fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
            }
            6 => {
                let _ = std::os::unix::fs::symlink(format!("d{a}"), self.join(format!("l{b}")));
            }
            _ => write(&dir.join(format!("s{b}/t")), format!("deep {a}\n")),
        }
    }

    fn status_through_watcher(&self) -> bool {
        let out = run_env(self, &["status"], &[("RUST_LOG", "debug")]);
        assert!(out.status.success(), "status failed");
        String::from_utf8_lossy(&out.stderr).contains("walked the watcher's changes")
    }
}

#[tear_pbt::test(runs = 12)]
fn a_status_through_the_watcher_leaves_nothing_for_a_full_walk() {
    let edit = gens::tuple((
        gens::u8_range(0..=7),
        gens::usize_range(0..=3),
        gens::usize_range(0..=3),
    ));
    property(gens::vec(edit, 1..=24), |_cx, edits| {
        let dir = TempDir::new("watch");
        let w = dir.value().join("w");
        fs::create_dir_all(&w).unwrap();
        ok(&w, &["init"]);
        for i in 0..4 {
            write(&w.join(format!("d{i}/f0")), format!("start {i}\n"));
        }
        ok(&w, &["status"]);
        ok(&w, &["watch", "--background"]);
        let _watching = Watching(&w);
        // The first status asks the watcher and records its token.
        w.status_through_watcher();
        let mut used = false;
        for batch in edits.chunks(3) {
            for &(kind, a, b) in batch {
                w.edit(kind, a, b);
            }
            used |= w.status_through_watcher();
            let full = run_env(&w, &["snapshot"], &[("SPEEDRUN_WATCH", "off")]);
            let said = String::from_utf8_lossy(&full.stdout).into_owned();
            prop_assert!(
                said.contains("already up to date"),
                "a full walk found more: {said}"
            );
        }
        prop_assert!(used, "no status read the watcher's changes");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
