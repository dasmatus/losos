//! Read-ahead hints: `log-hint` and `diff-hint` only say which files a
//! cold run reads early. Missing, stale, from another branch of history or
//! garbage, the output is the same as without one.

use crate::common::*;
use crate::snapshots::put_file;
use std::fs;
use std::path::Path;
use tear_pbt::prelude::*;

/// Running speedrun cold and planting hints, in a test's worktree.
trait Hints {
    /// `speedrun ARGS` on the cold path, which reads and writes the hints.
    fn ok_cold(&self, args: &[&str]) -> String;

    /// Leave `kind`'s hint here: none, an older one, garbage, or an id of
    /// no object.
    fn plant_hint(&self, stale: &[u8], kind: u8);
}

impl Hints for Path {
    fn ok_cold(&self, args: &[&str]) -> String {
        let out = run_env(self, args, &[("SPEEDRUN_CACHE", "cold")]);
        assert!(out.status.success(), "speedrun {args:?} failed");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn plant_hint(&self, stale: &[u8], kind: u8) {
        match kind {
            0 => {
                let _ = fs::remove_file(self);
            }
            1 => fs::write(self, stale).unwrap(),
            2 => fs::write(self, "not an id\n\u{0}\u{1}garbage").unwrap(),
            _ => fs::write(self, format!("{}\n", "ab".repeat(32))).unwrap(),
        }
    }
}

#[tear_pbt::test(runs = 8)]
fn log_and_diff_print_the_same_whatever_their_hints_say() {
    let hint = gens::u8_range(0..=3);
    property(
        (gens::usize_range(1..=5), gens::usize_range(1..=5), hint),
        |_cx, (first, more, kind)| {
            let dir = TempDir::new("hints");
            let w = dir.value().join("w");
            fs::create_dir_all(&w).unwrap();
            ok(&w, &["init"]);
            for i in 0..first {
                put_file(&w, "f", &format!("one {i}\n"));
                ok(&w, &["snapshot"]);
            }
            w.ok_cold(&["log"]);
            w.ok_cold(&["diff"]);
            let meta = w.join(".speedrun/workspaces/main");
            let stale_log = fs::read(meta.join("log-hint")).unwrap();
            let stale_diff = fs::read(meta.join("diff-hint")).unwrap();
            for i in 0..more {
                put_file(&w, "f", &format!("two {i}\n"));
                ok(&w, &["snapshot"]);
            }
            let (want_log, want_diff) = (ok(&w, &["log"]), ok(&w, &["diff"]));
            meta.join("log-hint").plant_hint(&stale_log, kind);
            meta.join("diff-hint").plant_hint(&stale_diff, kind);
            for _ in 0..2 {
                prop_assert_eq!(w.ok_cold(&["log"]), want_log.clone());
                prop_assert_eq!(w.ok_cold(&["diff"]), want_diff.clone());
            }
            prop_assert!(w.ok_cold(&["log", "--limit", "2"]).lines().count() <= 4);
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 1)]
fn a_file_read_again_for_being_new_is_not_read_on_every_run() {
    property(gens::usize_range(1..=3), |_cx, files| {
        let dir = TempDir::new("racy");
        let w = dir.value().join("w");
        fs::create_dir_all(&w).unwrap();
        ok(&w, &["init"]);
        for i in 0..files {
            put_file(&w, &format!("f{i}"), "same\n");
        }
        ok(&w, &["status"]);
        // Past the racy window the files are read once more, then trusted.
        std::thread::sleep(std::time::Duration::from_millis(2100));
        let debug = [("RUST_LOG", "debug")];
        run_env(&w, &["status"], &debug);
        let third = run_env(&w, &["status"], &debug);
        let said = String::from_utf8_lossy(&third.stderr).into_owned();
        prop_assert!(
            !said.contains("read again"),
            "the files were read again: {said}"
        );
    })
    .check();
}
