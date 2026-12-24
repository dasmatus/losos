//! Waiting for a writer in another process leaves the processor alone.

use losos_db::{Error, Open};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

/// Nanoseconds this thread has run on a processor.
fn work() -> u64 {
    let told = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
    told.split(' ').next().unwrap().parse().unwrap()
}

#[test]
fn a_statement_waits_without_work() {
    let folder = tempfile::tempdir().unwrap();
    let (file, held) = (folder.path().join("live.db"), folder.path().join("held"));
    let tables = Open::new()
        .shared()
        .wait(Duration::from_secs(1))
        .at(&file)
        .unwrap();
    tables
        .execute_batch("CREATE TABLE note (body TEXT)")
        .unwrap();
    let mut writer = Command::new(std::env::current_exe().unwrap())
        .args(["hold_the_file", "--ignored", "--exact"])
        .env("LOSOS_DB_FILE", &file)
        .spawn()
        .unwrap();
    while !held.exists() {
        std::thread::sleep(Duration::from_millis(10));
    }
    let before = work();
    let refused = tables.execute("INSERT INTO note VALUES ('one')", []);
    let spent = Duration::from_nanos(work() - before);
    writer.kill().unwrap();
    writer.wait().unwrap();
    assert!(matches!(refused, Err(Error::Busy(_))), "{refused:?}");
    assert!(spent < Duration::from_millis(300), "{spent:?}");
    tables
        .execute("INSERT INTO note VALUES ('one')", [])
        .unwrap();
}

#[test]
#[ignore = "the other process of the test above"]
fn hold_the_file() {
    let file = PathBuf::from(std::env::var("LOSOS_DB_FILE").unwrap());
    let tables = Open::new()
        .shared()
        .wait(Duration::from_secs(20))
        .at(&file)
        .unwrap();
    tables.execute_batch("BEGIN IMMEDIATE").unwrap();
    std::fs::write(file.with_file_name("held"), "").unwrap();
    std::thread::sleep(Duration::from_secs(60));
}
