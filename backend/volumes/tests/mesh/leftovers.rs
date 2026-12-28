//! What a box that went off halfway through something left on its disk.

use losos_volumes::block::{Block, Version};
use losos_volumes::message::{Reply, Request};
use losos_volumes::store::Store;

use crate::common::Mesh;

/// A delete unlinks the copy first and its journal after. A new volume of
/// the same name must not start with what that journal still says.
#[test]
fn a_new_copy_takes_nothing_from_a_deleted_ones_journal() {
    let mesh = Mesh::empty(1);
    let root = mesh.folder().join("box0");
    let journal = root.join("db.volume-wal");
    let old = root.join("old");
    let mut store = Store::create(&old, mesh.record()).expect("the old copy");
    let block = Block::new(7, Version::new(5), Mesh::block(7));
    store.commit(Version::new(5), &[block]).expect("commit");
    std::fs::copy(root.join("old-wal"), &journal).expect("its journal");
    drop(store);
    std::fs::remove_file(&old).expect("deleted");

    let record = mesh.record().clone();
    let host = &mesh.hosts()[0];
    let made = host
        .shelf()
        .answer("box0", Request::Create { record }.into());
    let version = Version::default();
    assert_eq!(*made.head(), Reply::Done { version });
    assert_eq!(mesh.stamps("box0"), []);
}
