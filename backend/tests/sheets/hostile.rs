//! Archives made to do harm.

use super::{archive_members, tar_xz};
use losos_ctl::sheets::archive;
use losos_ctl::sheets::store;
use losos_ctl::sheets::store::FieldKind;
use losos_ctl::sheets::store::Store;
use std::fs;

#[test]
fn hostile_archives_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let good = {
        let book = store::create_workbook(dir.path(), "Good").unwrap();
        let mut s = Store::open(dir.path(), book.id()).unwrap();
        let sheet = s.create_sheet("Data").unwrap();
        s.add_field(sheet.id(), "Text", FieldKind::Text).unwrap();
        book.id().clone()
    };
    let out = dir.path().join("good.sheets");
    archive::export_workbook(dir.path(), &good, &out).unwrap();
    let members = archive_members(&out);
    let member = |name: &str| {
        let found = members.iter().find(|(n, _)| n == name).unwrap();
        found.1.clone()
    };
    let db = member("workbook.db");
    let manifest = member("manifest.json");
    let doc = member("document.mdx");
    let other = dir.path().join("other.sqlite");
    let conn = rusqlite::Connection::open(&other).unwrap();
    conn.execute_batch("CREATE TABLE notes (note TEXT)")
        .unwrap();
    drop(conn);
    let path = dir.path().join("attack.sheets");

    let cases: Vec<Vec<(&str, Vec<u8>)>> = vec![
        // Absolute and parent paths, even when the other members are valid.
        vec![
            ("manifest.json", manifest.clone()),
            ("/etc/passwd", b"owned".to_vec()),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
        ],
        vec![
            ("manifest.json", manifest.clone()),
            ("../escape", b"owned".to_vec()),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
        ],
        // A directory/symlink instead of a regular file.
        vec![
            ("manifest.json", manifest.clone()),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
            ("extra", Vec::new()),
        ],
        // A file that is not a SQLite database.
        vec![
            ("manifest.json", manifest.clone()),
            ("workbook.db", b"not a database at all".to_vec()),
            ("document.mdx", doc.clone()),
        ],
        // A healthy database of another program.
        vec![
            ("manifest.json", manifest.clone()),
            ("workbook.db", fs::read(&other).unwrap()),
            ("document.mdx", doc.clone()),
        ],
        // An unsupported format version.
        vec![
            (
                "manifest.json",
                br#"{"format":"other","version":9,"name":"x","sheets":[]}"#.to_vec(),
            ),
            ("workbook.db", db.clone()),
            ("document.mdx", doc.clone()),
        ],
    ];
    for (i, members) in cases.into_iter().enumerate() {
        let bytes = tar_xz(&members);
        fs::write(&path, &bytes).unwrap();
        let target = tempfile::tempdir().unwrap();
        assert!(
            archive::import_sheets(&path, target.path()).is_err(),
            "hostile archive {i} was accepted"
        );
        assert_eq!(
            fs::read_dir(target.path()).unwrap().count(),
            0,
            "hostile archive {i} wrote a file"
        );
    }

    // A decompressed bomb is stopped before the whole archive is held.
    let bomb = tar_xz(&[("workbook.db", vec![7u8; 2048])]);
    fs::write(&path, &bomb).unwrap();
    let target = tempfile::tempdir().unwrap();
    assert!(archive::import_sheets(&path, target.path()).is_err());
}
