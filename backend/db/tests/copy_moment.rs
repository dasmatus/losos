//! A copy taken while another process writes shows one moment: a change to
//! two tables is in it whole, or not at all.

use losos_db::Open;
use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;

/// A process that adds one row to each table per change, until dropped.
struct Service(Child);

impl Service {
    fn open() -> Open {
        Open::new().shared().wait(Duration::from_secs(20))
    }

    fn start(file: &Path) -> Self {
        let mut run = Command::new(std::env::current_exe().unwrap());
        run.args(["write_until_stopped", "--ignored", "--exact"]);
        Self(run.env("LOSOS_DB_FILE", file).spawn().unwrap())
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.0.kill().unwrap();
        self.0.wait().unwrap();
    }
}

#[test]
fn a_copy_shows_one_moment() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("live.db");
    let make = "CREATE TABLE first (body TEXT); CREATE TABLE last (body TEXT);";
    Service::open()
        .at(&file)
        .unwrap()
        .execute_batch(make)
        .unwrap();
    let service = Service::start(&file);
    let mut newest = 0;
    for turn in 0..30 {
        std::thread::sleep(Duration::from_millis(40));
        let copy = folder.path().join(format!("copy-{turn}.db"));
        Service::open().copy(&file, &copy).unwrap();
        let count = "SELECT (SELECT count(*) FROM first), (SELECT count(*) FROM last)";
        let copied = Open::new().read_only().at(&copy).unwrap();
        let (first, last): (i64, i64) = copied
            .query_row(count, [], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        assert_eq!(first, last, "copy {turn}");
        assert!(first >= newest, "copy {turn} is older than the one before");
        newest = first;
        assert!(!folder.path().join(format!("copy-{turn}.db.bytes")).exists());
    }
    drop(service);
    assert!(newest > 0);
}

#[test]
#[ignore = "the other process of the test above"]
fn write_until_stopped() {
    let file = std::env::var_os("LOSOS_DB_FILE").unwrap();
    let mut live = Service::open().at(Path::new(&file)).unwrap();
    loop {
        let change = live.transaction().unwrap();
        for table in ["first", "last"] {
            let add = format!("INSERT INTO {table} VALUES (?1)");
            change.execute(&add, ["x".repeat(3000)]).unwrap();
        }
        change.commit().unwrap();
        std::thread::sleep(Duration::from_millis(2));
    }
}
