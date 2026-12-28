//! Opening a file for sharing while another thread here closes it waits,
//! and does not fail.

use losos_db::Open;
use std::time::Duration;

#[test]
fn threads_that_open_and_close_one_file_wait_for_each_other() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("sheet.db");
    let open = || Open::new().shared().wait(Duration::from_secs(20));
    open()
        .at(&file)
        .unwrap()
        .execute_batch("CREATE TABLE edit (body TEXT)")
        .unwrap();
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                for _ in 0..200 {
                    let tables = open().at(&file).unwrap();
                    tables.execute("INSERT INTO edit VALUES ('x')", []).unwrap();
                }
            });
        }
    });
    let count: i64 = open()
        .at(&file)
        .unwrap()
        .query_row("SELECT count(*) FROM edit", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 800);
}
