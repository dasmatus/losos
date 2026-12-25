//! `sync push-git` to a local path, given relative to where it runs.

use crate::common::*;
use std::fs;

use tear_pbt::prelude::*;

#[tear_pbt::test(runs = 4)]
fn push_git_lands_at_a_relative_path_and_clones() {
    let target = gens::constant_from([
        "out.git".to_string(),
        "../out.git".to_string(),
        "deep/er/out.git".to_string(),
    ]);
    let body = gens::alphanumeric().min_len(1).max_len(12);
    property((target, body), |_cx, (target, body)| {
        let dir = TempDir::new("push-git");
        let work = dir.value().join("work");
        fs::create_dir_all(&work).unwrap();
        ok(&work, &["init"]);
        write(&work.join("f.txt"), format!("{body}\n"));
        ok(&work, &["status"]);
        ok(&work, &["sync", "push-git", &target]);

        let bare = work.join(&target);
        let clone = dir.value().join("cloned");
        git(&["clone", "-q", s(&bare), s(&clone)], dir.value());
        prop_assert_eq!(read(&clone.join("f.txt")), format!("{body}\n"));
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
