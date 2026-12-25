//! Mesh CI on a file an older build kept with SQLite.

use super::*;
use crate::older_tables::OlderTables;
use losos_db::Open;

#[test]
fn an_older_builds_runs_come_over_and_its_file_stays() {
    let dir = tempfile::tempdir().unwrap();
    let file = OlderTables::leave(dir.path(), "ci.db", include_str!("older.sql"));
    let s = Store::open(&file).unwrap();
    let run = s.run(31).unwrap().unwrap();
    assert_eq!((run.number, run.title.as_str()), (7, "Pack the ISO"));
    let job = s.job(58).unwrap().unwrap();
    assert_eq!(job.matrix["arch"], "x86_64");
    assert_eq!(job.outputs["size"], "812");
    assert!(job.continue_on_error);
    assert_eq!((job.exit_code, job.log_len), (Some(0), 640));
    assert_eq!(s.setting("lend").unwrap().as_deref(), Some("never"));
    assert!(OlderTables::beside(&file, ".before-turso").exists());

    let next = NewRun {
        owner: "juraj",
        repo: "salmon-linux",
        ..new_run()
    };
    let next = s.create_run(&next, State::Queued, "").unwrap();
    assert_eq!(s.run(next).unwrap().unwrap().number, 8);

    let copy = dir.path().join("copy.db");
    Open::new().copy(&file, &copy).unwrap();
    assert_eq!(Store::open(&copy).unwrap().active_runs().unwrap().len(), 1);
}
