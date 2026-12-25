//! Pull conflicts, and output into a closed pipe.

use crate::common::*;
use std::fmt::Write as _;
use std::fs;
use std::process::{Command, Stdio};

use tear_pbt::prelude::*;

#[tear_pbt::test(runs = 8)]
fn a_pull_conflict_resolves_into_a_merge_both_sides_can_pull() {
    let side = gens::alphanumeric().min_len(1).max_len(8);
    property((side.clone(), side), |_cx, (from_a, from_b)| {
        assume!(from_a != from_b && from_a != "base" && from_b != "base");
        let dir = TempDir::new("conflict");
        let a = dir.value().join("a");
        fs::create_dir_all(&a).unwrap();
        ok(&a, &["init"]);
        write(&a.join("f.txt"), "base\n");
        ok(&a, &["status"]);
        let bare = dir.value().join("bare");
        ok(&a, &["sync", "push", s(&bare)]);
        let b = dir.value().join("b");
        ok(&a, &["clone", s(&bare), s(&b)]);

        write(&a.join("f.txt"), format!("{from_a}\n"));
        ok(&a, &["status"]);
        ok(&a, &["sync", "push", s(&bare)]);
        write(&b.join("f.txt"), format!("{from_b}\n"));
        ok(&b, &["status"]);
        let out = run(&b, &["sync", "pull", s(&bare)]);
        prop_assert!(!out.status.success(), "a conflicting pull fails");
        prop_assert!(String::from_utf8_lossy(&out.stderr).contains("f.txt"));
        prop_assert_eq!(
            read(&b.join("f.txt")),
            format!("<<<<<<< workspace 'main'\n{from_b}\n=======\n{from_a}\n>>>>>>> the remote\n")
        );

        // Resolving and running anything records the merge with both
        // parents, so the push fast-forwards over a's snapshot.
        write(&b.join("f.txt"), "from both\n");
        ok(&b, &["status"]);
        prop_assert!(ok(&b, &["log"]).contains("parents:"));
        ok(&b, &["sync", "push", s(&bare)]);
        ok(&a, &["sync", "pull", s(&bare)]);
        prop_assert_eq!(read(&a.join("f.txt")), "from both\n");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 4)]
fn output_into_a_closed_pipe_is_not_a_panic() {
    // `diff` prints every added line: far past the pipe's buffer.
    property(gens::usize_range(5_000..=20_000), |_cx, n| {
        let dir = TempDir::new("pipe");
        ok(dir.value(), &["init"]);
        let body = (0..n).fold(String::new(), |mut out, i| {
            let _ = writeln!(out, "line {i:08}");
            out
        });
        write(&dir.value().join("f.txt"), body);
        ok(dir.value(), &["snapshot"]);
        let mut child = Command::new(bin())
            .current_dir(dir.value())
            .arg("diff")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        drop(child.stdout.take());
        let out = child.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        prop_assert!(!stderr.contains("panicked"), "{stderr}");
        prop_assert!(out.status.success(), "{stderr}");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
