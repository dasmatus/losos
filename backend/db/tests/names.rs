//! A new file and its log are there, with their names on the disk, before a
//! caller can commit a first row.

use losos_db::Open;
use std::fs;

#[test]
fn a_new_file_and_its_log_are_made_by_opening() {
    let folder = tempfile::tempdir().unwrap();
    for (name, open) in [("shared.db", Open::new().shared()), ("own.db", Open::new())] {
        let file = folder.path().join(name);
        let log = folder.path().join(format!("{name}-wal"));
        let tables = open.at(&file).unwrap();
        assert!(file.exists() && log.exists(), "{name}");
        // A log made later would have a name nobody has synced.
        let made = |path| std::os::unix::fs::MetadataExt::ino(&fs::metadata(path).unwrap());
        let before = (made(&file), made(&log));
        tables
            .execute_batch("CREATE TABLE note (body TEXT); INSERT INTO note VALUES ('x')")
            .unwrap();
        assert_eq!(before, (made(&file), made(&log)), "{name}");
    }
}
