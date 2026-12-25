//! Files a build that used SQLite left, opened by this one.

use super::another_process;
use crate::cloud::mesh::db::Db;
use crate::cloud::store::Store;
use std::path::Path;

/// Write `scripts` into `file` as SQLite does and stop without folding the
/// write-ahead log in, as a box that lost power leaves it.
fn left_by_an_older_build(file: &Path, scripts: &[&str]) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let old = rusqlite::Connection::open(file).unwrap();
    // Rows go in table by table, before the ones they refer to.
    old.execute_batch(
        "PRAGMA foreign_keys = OFF; PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;",
    )
    .unwrap();
    for script in scripts {
        old.execute_batch(script).unwrap();
    }
    // Closing would fold the log in, so its files are copied away first.
    let kept = tempfile::tempdir().unwrap();
    for end in ["", "-wal"] {
        let name = format!("{}{end}", file.display());
        std::fs::copy(&name, kept.path().join(format!("tables{end}"))).unwrap();
    }
    drop(old);
    for end in ["", "-wal"] {
        let name = format!("{}{end}", file.display());
        std::fs::copy(kept.path().join(format!("tables{end}")), &name).unwrap();
    }
}

fn an_older_box(root: &Path) {
    left_by_an_older_build(
        &root.join("cloud.db"),
        &[
            include_str!("../../../../../nix/tests/cloud-old-tables/files.sql"),
            include_str!("../../../../../nix/tests/cloud-old-tables/apps.sql"),
        ],
    );
    left_by_an_older_build(
        &root.join(".mesh/mesh.db"),
        &[include_str!(
            "../../../../../nix/tests/cloud-old-tables/mesh.sql"
        )],
    );
}

#[test]
fn an_older_builds_rows_come_over_and_its_files_stay() {
    let dir = tempfile::tempdir().unwrap();
    an_older_box(dir.path());
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.instance(), "ocoldbuild01");
    assert_eq!(store.stat("notshared", "Booth plan.md").unwrap().id(), 41);
    let mesh = Db::open(&dir.path().join(".mesh/mesh.db")).unwrap();
    assert_eq!(*mesh.outgoing("oldshare01").unwrap().file_id(), 41);
    for file in ["cloud.db", ".mesh/mesh.db"] {
        let kept = dir.path().join(format!("{file}.before-turso"));
        assert!(kept.exists(), "{file}");
    }
}

#[test]
fn processes_that_start_at_once_carry_an_old_file_once() {
    let dir = tempfile::tempdir().unwrap();
    an_older_box(dir.path());
    let jobs: Vec<_> = (0..3)
        .map(|_| another_process("writes_twenty_files", dir.path()))
        .collect();
    for job in jobs {
        let out = job.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(out.status.success(), "{said}");
    }
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.recent("alice", 100).unwrap().len(), 60);
    assert_eq!(store.stat("notshared", "Booth plan.md").unwrap().id(), 41);
}
