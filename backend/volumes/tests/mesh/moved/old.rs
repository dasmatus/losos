//! A copy as an older build kept it.

use crate::common::Mesh;
use losos_volumes::block::Version;
use losos_volumes::message::Reply;
use losos_volumes::message::Request;
use losos_volumes::store::Store;
use rusqlite::Connection;
use std::path::Path;
use std::path::PathBuf;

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
        let record = serde_json::to_string(mesh.record()).expect("record");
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

    pub(super) fn is_whole(mesh: &Mesh, file: &Path) {
        let store = Store::open(file).expect("a copy the engine writes to");
        let meta = store.meta().expect("meta");
        assert_eq!((meta.version(), meta.epoch()), (Version::new(9), 3));
        assert_eq!((&**meta.writer(), meta.record()), ("box1", mesh.record()));
        let places: Vec<u64> = (0..6000).collect();
        for block in store.read(&places).expect("blocks") {
            let place = i64::try_from(block.index()).expect("small") / 2;
            if block.index() % 2 == 1 {
                assert_eq!(block.stamp(), Version::default());
                continue;
            }
            assert_eq!(block.stamp(), Version::new(place % 9 + 1));
            let empty = place % 5 == 0;
            assert_eq!(block.data().is_empty(), empty);
            assert!(empty || *block.data() == Self::data(place), "{place}");
        }
    }

    pub(crate) fn find(mesh: &Mesh) -> Reply {
        let name = mesh.record().name().clone();
        let asked = Request::Find { name };
        mesh.hosts()[0]
            .shelf()
            .answer("box0", asked.into())
            .into_head()
    }
}
