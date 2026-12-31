//! A sealed volume, which one box alone can read: while that box has its
//! own copy, nothing the others say of theirs changes what it reads.

use losos_volumes::block::{Block, Version};
use losos_volumes::message::{Holder, Message, Reply, Request};
use losos_volumes::record::Record;
use losos_volumes::state::State;

use crate::common::Mesh;

struct Told;

impl Mesh {
    /// Boxes with a copy each of a volume only `box0` can read.
    fn sealed(count: usize) -> Self {
        let mut mesh = Self::empty(count);
        let plain = mesh.record().clone();
        *mesh.record_mut() = Record::build()
            .name(plain.name().clone())
            .id(plain.id().clone())
            .blocks(plain.blocks())
            .boxes(plain.boxes().clone())
            .sealed(true)
            .done();
        mesh.with_copies()
    }
}

impl Told {
    fn state(mesh: &Mesh, at: usize) -> State {
        let find = Request::Find { name: "db".into() };
        let shelf = mesh.hosts()[at].shelf();
        let found = shelf.answer("box0", find.into()).into_head();
        let Reply::Found { state: Some(state) } = found else {
            panic!("{found:?}");
        };
        state
    }

    fn holder(epoch: u32) -> Holder {
        Holder::build()
            .name("db".into())
            .id("1".into())
            .writer("box0".into())
            .epoch(epoch)
            .done()
    }

    /// Have the copy on box `at` claim an epoch it was never promised.
    fn promise(mesh: &Mesh, at: usize, epoch: u32) {
        let over = Self::state(mesh, at).epoch();
        let volume = Self::holder(epoch);
        let asked = Request::Promise { volume, over };
        let told = mesh.hosts()[at].shelf().answer("box0", asked.into());
        assert!(matches!(told.head(), Reply::Done { .. }), "{told:?}");
    }

    async fn write(mesh: &Mesh, byte: u8) {
        let writer = mesh.open("box0").await.expect("open");
        let block = vec![(1, Mesh::block(byte))];
        writer.write(block).await.expect("write");
        writer.flush().await.expect("flush");
        writer.release().await;
    }

    async fn read(mesh: &Mesh) -> Vec<u8> {
        let writer = mesh.open("box0").await.expect("open");
        writer.tend().await;
        let read = writer.read(&[1]).await.expect("read").remove(0);
        writer.release().await;
        read
    }
}

#[tokio::test]
async fn a_box_that_claims_newer_data_is_not_believed() {
    let mesh = Mesh::sealed(3);
    Told::write(&mesh, 5).await;
    Told::promise(&mesh, 2, 800);
    let volume = Told::holder(800);
    let from = Told::state(&mesh, 2).version();
    let to = Version::start_of(900);
    let forged = Block::new(1, to, Mesh::block(66));
    let commit = Message::new(Request::Commit { volume, from, to }, vec![forged]);
    let told = mesh.hosts()[2].shelf().answer("box0", commit).into_head();
    assert_eq!(told, Reply::Done { version: to });
    assert_eq!(Told::read(&mesh).await, Mesh::block(5));

    // The forged copy was written over, so it is one of three again.
    mesh.cut("box1", true);
    assert_eq!(Told::read(&mesh).await, Mesh::block(5));
}

#[tokio::test]
async fn an_epoch_at_the_end_of_its_range_locks_nobody_out() {
    let mesh = Mesh::sealed(3);
    Told::write(&mesh, 5).await;
    Told::promise(&mesh, 2, u32::MAX);
    Told::write(&mesh, 6).await;
    assert_eq!(Told::read(&mesh).await, Mesh::block(6));
    // One that is a little ahead is an honest leftover, and comes back.
    Told::promise(&mesh, 1, 40);
    let writer = mesh.open("box0").await.expect("open");
    assert!(writer.in_step().contains(&"box1".to_string()));
}

#[tokio::test(start_paused = true)]
async fn no_write_is_safe_before_the_boxs_own_copy_has_it() {
    let mesh = Mesh::sealed(3);
    let writer = std::sync::Arc::new(mesh.open("box0").await.expect("open"));
    mesh.cut("box0", true);
    writer
        .write(vec![(1, Mesh::block(9))])
        .await
        .expect("gathers");
    let flush = tokio::spawn({
        let writer = writer.clone();
        async move { writer.flush().await }
    });
    tokio::time::sleep(std::time::Duration::from_secs(20)).await;
    assert!(!flush.is_finished(), "two copies are not enough here");
    mesh.cut("box0", false);
    assert_eq!(flush.await.expect("task"), Ok(()));
    assert_eq!(writer.in_step().len(), 3);
}

#[tokio::test]
async fn a_lost_copy_comes_back_from_the_other_boxes() {
    let mut mesh = Mesh::sealed(3);
    Told::write(&mesh, 5).await;
    mesh.wipe(0);
    assert_eq!(Told::read(&mesh).await, Mesh::block(5));
    mesh.cut("box1", true);
    assert_eq!(
        Told::read(&mesh).await,
        Mesh::block(5),
        "from its own again"
    );
}
