//! Copies made by a build that kept them in SQLite's shrinking files.

use std::path::{Path, PathBuf};
use std::time::Duration;

use losos_volumes::block::Version;
use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::shelf::Shelf;
use losos_volumes::store::Store;
use rusqlite::Connection;

use crate::common::Mesh;

/// The file of such a copy on box0, still open with a full log, as a power
/// cut leaves it when both are copied.
pub(crate) struct Old;

impl Old {
    pub(crate) fn at(mesh: &Mesh) -> PathBuf {
        let root = mesh.folder().join("box0");
        let made = root.join("made");
        let db = Connection::open(&made).expect("SQLite");
        db.execute_batch(
            "PRAGMA page_size = 4096;
             PRAGMA auto_vacuum = INCREMENTAL;
             PRAGMA journal_mode = WAL;
             CREATE TABLE meta (record TEXT, version INTEGER, epoch INTEGER, writer TEXT);
             CREATE TABLE blocks (place INTEGER PRIMARY KEY, stamp INTEGER, data BLOB);
             CREATE INDEX stamps ON blocks (stamp, place);
             CREATE TABLE staged (place INTEGER PRIMARY KEY, stamp INTEGER, data BLOB);",
        )
        .expect("tables");
        let record = serde_json::to_string(&mesh.record).expect("record");
        let meta = "INSERT INTO meta VALUES (?1, 9, 3, 'box1')";
        db.execute(meta, [record]).expect("meta");
        let add = "INSERT INTO blocks VALUES (?1, ?2, ?3)";
        for place in 0..3000_i64 {
            let data = if place % 5 == 0 {
                Vec::new()
            } else {
                Self::data(place)
            };
            db.execute(add, rusqlite::params![place * 2, place % 9 + 1, data])
                .expect("a block");
            if place == 2000 {
                db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
                    .expect("into the file");
            }
        }
        let file = root.join("db.volume");
        std::fs::copy(&made, &file).expect("its file");
        std::fs::copy(root.join("made-wal"), root.join("db.volume-wal")).expect("its log");
        drop(db);
        std::fs::remove_file(made).expect("the first one");
        file
    }

    pub(crate) fn data(place: i64) -> Vec<u8> {
        place.to_le_bytes().repeat(512)
    }

    fn is_whole(mesh: &Mesh, file: &Path) {
        let store = Store::open(file).expect("a copy the engine writes to");
        let meta = store.meta().expect("meta");
        assert_eq!((meta.version, meta.epoch), (Version(9), 3));
        assert_eq!((&*meta.writer, meta.record), ("box1", mesh.record.clone()));
        let places: Vec<u64> = (0..6000).collect();
        for block in store.read(&places).expect("blocks") {
            let place = i64::try_from(block.index).expect("small") / 2;
            if block.index % 2 == 1 {
                assert_eq!(block.stamp, Version::default());
                continue;
            }
            assert_eq!(block.stamp, Version(place % 9 + 1));
            let empty = place % 5 == 0;
            assert_eq!(block.data.is_empty(), empty);
            assert!(empty || block.data == Self::data(place), "{place}");
        }
    }

    pub(crate) fn find(mesh: &Mesh) -> Reply {
        let name = mesh.record.name.clone();
        let asked = Request::Find { name };
        mesh.hosts[0].shelf.answer("box0", asked.into()).head
    }
}

#[test]
fn an_older_builds_copy_is_moved_whole_and_kept() {
    let mesh = Mesh::empty(1);
    let file = Old::at(&mesh);
    let before = std::fs::read(&file).expect("the old file");
    let early = Old::find(&mesh);
    assert!(matches!(early, Reply::Refused { .. }), "{early:?}");
    assert_eq!(std::fs::read(&file).expect("untouched"), before);

    mesh.hosts[0].shelf.move_old().expect("the shelf");
    let kept = mesh.folder().join("box0/1.before-turso");
    assert_eq!(std::fs::read(&kept).expect("kept"), before);
    let Reply::Found { state: Some(state) } = Old::find(&mesh) else {
        panic!("no copy");
    };
    assert_eq!(state.version, Version(9));
    mesh.hosts[0].shelf.move_old().expect("the shelf");
    let copy = mesh.folder().join("copy");
    for tail in ["", "-wal"] {
        let from = format!("{}{tail}", file.display());
        std::fs::copy(from, format!("{}{tail}", copy.display())).expect("a look");
    }
    Old::is_whole(&mesh, &copy);
}

/// The power goes at each step of the move. No box hears that there is no
/// copy, and the next start finishes it.
#[test]
fn a_move_cut_short_is_done_again() {
    for step in 0..6 {
        let mesh = Mesh::empty(1);
        let file = Old::at(&mesh);
        let root = mesh.folder().join("box0");
        let link = |from: &str, to: &str| {
            std::fs::hard_link(root.join(from), root.join(to)).expect("a second name");
        };
        let gone = |name: &str| std::fs::remove_file(root.join(name)).expect(name);
        std::fs::write(root.join("db.moved"), "half a file").expect("half");
        std::fs::write(root.join("db.moved-wal"), "half a log").expect("half");
        link("db.volume-wal", "1.before-turso-wal");
        if step > 0 {
            link("db.volume", "1.before-turso");
        }
        if step > 1 {
            std::fs::write(root.join("db.moving"), "1").expect("the note");
        }
        if step > 2 {
            gone("db.volume");
        }
        if step > 3 {
            gone("db.volume-wal");
        }
        if step > 4 {
            mesh.hosts[0].shelf.move_old().expect("the shelf");
            std::fs::write(root.join("db.moving"), "1").expect("the note again");
        }
        let early = Old::find(&mesh);
        assert!(matches!(early, Reply::Refused { .. }), "{step}: {early:?}");
        let make = Request::Create {
            record: mesh.record.clone(),
        };
        let new = mesh.hosts[0].shelf.answer("box0", make.into()).head;
        assert!(matches!(new, Reply::Refused { .. }), "{step}: {new:?}");
        mesh.hosts[0].shelf.move_old().expect("the shelf");
        Old::is_whole(&mesh, &file);
        assert!(!root.join("db.moving").exists() && !root.join("db.moved").exists());
    }
}

/// One that finds no space, say, can still be deleted, all of it.
#[test]
fn a_copy_not_moved_yet_is_deleted_whole() {
    for (note, file) in [(false, true), (true, true), (true, false)] {
        let mesh = Mesh::empty(1);
        let old = Old::at(&mesh);
        let root = mesh.folder().join("box0");
        std::fs::hard_link(&old, root.join("1.before-turso")).expect("a second name");
        let _ = std::fs::copy(root.join("db.volume-wal"), root.join("1.before-turso-wal"));
        if note {
            std::fs::write(root.join("db.moving"), "1").expect("the note");
        }
        if !file {
            std::fs::remove_file(&old).expect("the file");
            std::fs::remove_file(root.join("db.volume-wal")).expect("its log");
        }
        let lease = Duration::from_millis(300);
        let shelf = Shelf::new(root.clone(), lease);
        let listed = shelf.answer("box0", Request::List.into()).head;
        let records = vec![mesh.record.clone()];
        assert_eq!(listed, Reply::Volumes { records });
        let volume = Holder {
            name: mesh.record.name.clone(),
            id: mesh.record.id.clone(),
            writer: "box0".into(),
            epoch: 0,
        };
        let remove = || Request::Remove {
            volume: volume.clone(),
        };
        let early = shelf.answer("box0", remove().into()).head;
        assert!(matches!(early, Reply::Refused { .. }), "{early:?}");
        std::thread::sleep(lease);
        let gone = shelf.answer("box0", remove().into()).head;
        assert!(matches!(gone, Reply::Done { .. }), "{gone:?}");
        shelf.move_old().expect("the shelf");
        let left = std::fs::read_dir(&root).expect("the shelf");
        let left: Vec<_> = left.map(|file| file.expect("a file").file_name()).collect();
        assert_eq!(left, ["1.deleted"]);
    }
}
