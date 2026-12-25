//! Taking the blocks a copy put aside while it caught up.

use losos_volumes::block::{Block, Version};
use losos_volumes::store::Store;
use rusqlite::Connection;

use crate::common::Mesh;
use crate::moved::Old;

/// The app wrote a block again while the copy caught up: what the copy had
/// there before is dropped, and the new one is not.
#[test]
fn a_block_written_again_is_not_forgotten() {
    let mesh = Mesh::empty(1);
    let mut store = Store::create(&mesh.folder().join("copy"), mesh.record()).expect("a copy");
    let block = |index, stamp| Block::new(index, Version::new(stamp), Old::data(stamp));
    store
        .commit(Version::new(5), &[block(1, 5), block(2, 5)])
        .expect("commit");
    store.stage(true, &[block(1, 9)]).expect("aside");
    store.adopt(Version::new(9), &[1, 2]).expect("adopt");
    let left = store.read(&[1, 2]).expect("read");
    assert_eq!(left[0], block(1, 9));
    assert_eq!(left[1].stamp(), Version::default());
}

/// A cut while blocks put aside are taken, in SQLite's words what the first
/// step leaves: opening the copy goes on from there.
#[test]
fn taking_blocks_goes_on_after_a_cut() {
    let mesh = Mesh::empty(1);
    let file = mesh.folder().join("copy");
    let mut store = Store::create(&file, mesh.record()).expect("a copy");
    let block = |index, stamp| Block::new(index, Version::new(stamp), Old::data(7));
    let old: Vec<Block> = (0..20).map(|index| block(index, 1)).collect();
    store.commit(Version::new(1), &old).expect("commit");
    let new: Vec<Block> = (10..5000).map(|index| block(index, 2)).collect();
    store.stage(true, &new).expect("aside");
    drop(store);
    let db = Connection::open(&file).expect("SQLite");
    db.execute_batch(
        "BEGIN;
         INSERT INTO aside VALUES (3, NULL, NULL);
         INSERT INTO taking VALUES (2);
         UPDATE meta SET version = NULL;
         COMMIT;",
    )
    .expect("the first step");
    drop(db);
    let mut store = Store::open(&file).expect("open");
    store.be_whole().expect("the rest");
    assert_eq!(store.meta().expect("meta").version(), Version::new(2));
    let left = store.stamps((Version::default(), 0)).expect("stamps");
    assert_eq!(left.len(), 9 + 4990);
    assert!(left.iter().all(|block| block.index() != 3));
}
