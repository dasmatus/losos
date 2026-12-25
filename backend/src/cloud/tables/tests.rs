use crate::cloud::store::Store;
use crate::cloud::tables::Tables;
use std::path::Path;
use std::process::{Child, Command, Stdio};

mod old_files;

/// This test program again, running only `job` over the store in `root`.
fn another_process(job: &str, root: &Path) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "--nocapture"])
        .arg(format!("cloud::tables::tests::{job}"))
        .env("LOSOS_TEST_ROOT", root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn root_of_this_process() -> std::path::PathBuf {
    std::env::var_os("LOSOS_TEST_ROOT").unwrap().into()
}

#[test]
#[ignore = "run by the tests below, in a process of its own"]
fn writes_twenty_files() {
    let store = Store::open(&root_of_this_process()).unwrap();
    store.ensure_home("alice").unwrap();
    let me = std::process::id();
    for number in 0..20 {
        store
            .write_bytes("alice", &format!("{me}-{number}"), b"text")
            .unwrap();
    }
}

#[test]
fn processes_that_start_at_once_share_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let jobs: Vec<Child> = (0..4)
        .map(|_| another_process("writes_twenty_files", dir.path()))
        .collect();
    for job in jobs {
        let out = job.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(out.status.success(), "{said}");
    }
    let store = Store::open(dir.path()).unwrap();
    assert_eq!(store.recent("alice", 100).unwrap().len(), 80);
}

#[test]
fn a_file_only_read_stays_whole_for_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cloud.db");
    let old = rusqlite::Connection::open(&file).unwrap();
    old.execute_batch("CREATE TABLE note (body TEXT); INSERT INTO note VALUES ('kept');")
        .unwrap();
    drop(old);
    let tables = Tables::read(&file).unwrap();
    let body: String = tables
        .query_row("SELECT body FROM note", [], |row| row.get(0))
        .unwrap();
    assert_eq!(body, "kept");
    drop(tables);
    let old = rusqlite::Connection::open(&file).unwrap();
    let whole: String = old
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    let body: String = old
        .query_row("SELECT body FROM note", [], |row| row.get(0))
        .unwrap();
    assert_eq!((whole.as_str(), body.as_str()), ("ok", "kept"));
}

#[test]
#[ignore = "run by the test below, in a process of its own"]
fn reads_and_cannot_write() {
    let store = Store::read(&root_of_this_process()).unwrap();
    assert_eq!(*store.recent("alice", 10).unwrap()[0].name(), "a.md");
    assert!(store.write_bytes("alice", "b.md", b"1").is_err());
}

#[test]
fn another_process_reads_what_the_server_just_wrote() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Store::read(dir.path()).is_err(), "no store there yet");
    let server = Store::open(dir.path()).unwrap();
    server.ensure_home("alice").unwrap();
    server.write_bytes("alice", "a.md", b"1").unwrap();
    let out = another_process("reads_and_cannot_write", dir.path())
        .wait_with_output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{said}");
}
