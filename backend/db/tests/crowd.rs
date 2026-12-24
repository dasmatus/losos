//! Several processes that open one new file at the same moment. All of them
//! get in, and no row any of them kept is lost.

use losos_db::Open;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::Duration;

/// This test program, started again as one of the crowd.
struct Crowd;

impl Crowd {
    fn join(path: &std::path::Path) -> Child {
        Command::new(std::env::current_exe().unwrap())
            .args(["one_of_the_crowd", "--exact", "--ignored"])
            .env("LOSOS_DB_CROWD", path)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap()
    }
}

#[test]
#[ignore = "started by the test below"]
fn one_of_the_crowd() {
    let path = PathBuf::from(std::env::var_os("LOSOS_DB_CROWD").unwrap());
    let connection = Open::new()
        .shared()
        .wait(Duration::from_secs(30))
        .at(&path)
        .unwrap();
    // One at a time here loses a row most often if the file starts blank.
    let turn = std::fs::File::open(path.parent().unwrap()).unwrap();
    turn.lock().unwrap();
    connection
        .execute_batch("CREATE TABLE IF NOT EXISTS seen (process INTEGER)")
        .unwrap();
    drop(turn);
    connection
        .execute(
            "INSERT INTO seen VALUES (?1)",
            [i64::from(std::process::id())],
        )
        .unwrap();
}

#[test]
fn a_new_file_opens_for_all_of_them() {
    for round in 0..100 {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("new.db");
        let crowd: Vec<_> = (0..4).map(|_| Crowd::join(&path)).collect();
        for mut each in crowd {
            assert!(each.wait().unwrap().success(), "round {round}");
        }
        let seen: i64 = Open::new()
            .shared()
            .at(&path)
            .unwrap()
            .query_row("SELECT count(*) FROM seen", [], |row| row.get(0))
            .unwrap();
        assert_eq!(seen, 4);
    }
}
