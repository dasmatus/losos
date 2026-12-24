//! Writers killed in the middle of their work, several on one file.

use losos_db::{params, Open, Result, TransactionBehavior};
use std::io::Write as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// One writer: a process of its own that says each change it was told is
/// kept, until it is killed.
struct Writer {
    number: i64,
    child: Child,
}

impl Writer {
    fn open() -> Open {
        Open::new().shared().wait(Duration::from_secs(20))
    }

    fn start(file: &Path, number: i64, from: i64) -> Self {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["write_until_killed", "--ignored", "--exact", "--nocapture"])
            .env("LOSOS_DB_FILE", file)
            .env("LOSOS_DB_WRITER", number.to_string())
            .env("LOSOS_DB_FROM", from.to_string())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Self { number, child }
    }

    /// Kill it, and tell the last change it said was kept.
    fn kill(mut self) -> i64 {
        self.child.kill().unwrap();
        let said = String::from_utf8(self.child.wait_with_output().unwrap().stdout).unwrap();
        // The last line may be cut short.
        let whole = said.rsplit_once('\n').map_or("", |(whole, _)| whole);
        whole
            .lines()
            .filter_map(|line| line.strip_prefix("kept ")?.parse().ok())
            .max()
            .unwrap_or(0)
    }
}

#[test]
fn nothing_a_killed_writer_kept_is_lost() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("shared.db");
    let make = "CREATE TABLE done (writer INTEGER, change INTEGER, body BLOB)";
    Writer::open().at(&file).unwrap().execute(make, []).unwrap();
    let mut last = [0_i64; 3];
    for round in 0..8 {
        let writers: Vec<_> = (0..3)
            .zip(last)
            .map(|(number, from)| Writer::start(&file, number, from))
            .collect();
        std::thread::sleep(Duration::from_millis(400 + 61 * round));
        let killed: Vec<_> = writers
            .into_iter()
            .map(|each| (each.number, each.kill()))
            .collect();
        let look = Writer::open().at(&file).unwrap();
        look.check(&file).unwrap();
        for ((writer, kept), last) in killed.into_iter().zip(&mut last) {
            let (rows, newest): (i64, i64) = look
                .query_row(
                    "SELECT count(*), coalesce(max(change), 0) FROM done WHERE writer = ?1",
                    [writer],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap();
            assert!(
                newest >= kept,
                "writer {writer} kept {kept}, found {newest}"
            );
            assert_eq!(rows, newest * 3, "writer {writer} left half a change");
            *last = newest;
        }
    }
    assert!(last.iter().all(|changes| *changes > 0), "{last:?}");
}

#[test]
#[ignore = "the writer the test above starts and kills"]
fn write_until_killed() {
    let from = |name: &str| std::env::var(name).unwrap();
    let writer: i64 = from("LOSOS_DB_WRITER").parse().unwrap();
    let mut change: i64 = from("LOSOS_DB_FROM").parse().unwrap();
    let mut file = Writer::open().at(from("LOSOS_DB_FILE").as_ref()).unwrap();
    let mut said = std::io::stdout();
    writeln!(said).unwrap();
    loop {
        change += 1;
        let mut one = || -> Result<()> {
            let open = file.transaction_with_behavior(TransactionBehavior::Immediate)?;
            for _ in 0..3 {
                let add = "INSERT INTO done VALUES (?1, ?2, ?3)";
                open.execute(add, params![writer, change, vec![7_u8; 3000]])?;
            }
            open.commit()
        };
        one().unwrap();
        writeln!(said, "kept {change}").unwrap();
        said.flush().unwrap();
    }
}
