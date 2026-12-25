//! One copy asked for two things at once, and a long catching up.

use std::sync::Arc;
use std::time::Duration;

use losos_volumes::message::{Holder, Message, Reply, Request};

use crate::common::Mesh;

#[test]
fn two_volumes_never_share_a_name() {
    for _ in 0..20 {
        let mesh = Mesh::empty(1);
        let host = &mesh.hosts()[0];
        let make = |id: &str| {
            let record = mesh.record().clone().with_id(id.into());
            let made = host
                .shelf()
                .answer("box0", Request::Create { record }.into());
            matches!(*made.head(), Reply::Done { .. })
        };
        let (one, two) = std::thread::scope(|scope| {
            let one = scope.spawn(|| make("one"));
            let two = scope.spawn(|| make("two"));
            (one.join().expect("one"), two.join().expect("two"))
        });
        assert!(one != two, "one of them has the name");
        let name = mesh.record().name().clone();
        let there = host.shelf().answer("box0", Request::Find { name }.into());
        let Reply::Found { state: Some(state) } = there.head() else {
            panic!("{there:?}");
        };
        assert_eq!(*state.record().id(), if one { "one" } else { "two" });
    }
}

#[tokio::test(start_paused = true)]
async fn a_copying_ends_when_a_later_one_begins() {
    let mesh = Mesh::new(1);
    let writer = mesh.open("box0").await.expect("open");
    let volume = Holder::build()
        .name(mesh.record().name().clone())
        .id(mesh.record().id().clone())
        .writer("box0".into())
        .epoch(1)
        .done();
    let ask = |head: Request| {
        let blocks = Vec::new();
        let answer = mesh.hosts()[0]
            .shelf()
            .answer("box0", Message::new(head, blocks));
        matches!(*answer.head(), Reply::Done { .. })
    };
    let stage = |turn, first| Request::Stage {
        volume: volume.clone(),
        turn,
        first,
    };
    assert!(ask(stage(1, true)) && ask(stage(1, false)));
    assert!(ask(stage(2, true)), "the later one begins");
    assert!(!ask(stage(1, false)), "the earlier one is refused");
    let adopt = |turn| Request::Adopt {
        volume: volume.clone(),
        turn,
        to: losos_volumes::block::Version::new(9),
        forget: Vec::new(),
    };
    assert!(!ask(adopt(1)));
    assert!(ask(adopt(2)));
    assert!(!ask(stage(2, false)), "it is over");
    drop(writer);
}

#[tokio::test(start_paused = true)]
async fn a_waiting_flush_can_be_looked_at() {
    let mesh = Mesh::new(3);
    let writer = Arc::new(mesh.open("box0").await.expect("open"));
    mesh.cut("box1", true);
    mesh.cut("box2", true);
    let blocks = vec![(4, Mesh::block(4))];
    writer.write(blocks).await.expect("write");
    let waiting = tokio::spawn({
        let writer = writer.clone();
        async move { writer.flush().await }
    });
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert!(!waiting.is_finished());
    assert_eq!(writer.in_step(), ["box0"]);
    writer.give_up();
    let ended = tokio::time::timeout(Duration::from_secs(30), waiting).await;
    assert!(ended.expect("it ends").expect("task").is_err());
}

/// More blocks than one answer lists, some changed, some new, some written
/// on the lost copy alone.
#[tokio::test(start_paused = true)]
async fn a_long_catching_up_copies_what_differs() {
    let mesh = Mesh::sized(3, 1 << 20);
    let writer = mesh.open("box0").await.expect("open");
    let many = |from: u64, to: u64| (from..to).map(|place| (place, Vec::new())).collect();
    writer.write(many(0, 110_000)).await.expect("write");
    writer.flush().await.expect("flush");
    mesh.cut("box0", true);
    mesh.cut("box1", true);
    // Only box2 gets this one, and its writer never hears of a majority.
    let lone = vec![(7, Mesh::block(7)), (500_000, Mesh::block(5))];
    writer.write(lone).await.expect("write");
    let flush = tokio::time::timeout(Duration::from_secs(5), writer.flush());
    assert!(flush.await.is_err());
    drop(writer);

    mesh.cut("box0", false);
    mesh.cut("box1", false);
    mesh.cut("box2", true);
    Mesh::lease_ends();
    let next = mesh.open("box1").await.expect("open elsewhere");
    let mut blocks: Vec<(u64, Vec<u8>)> = many(110_000, 215_000);
    blocks.push((3, Mesh::block(3)));
    next.write(blocks).await.expect("write");
    next.flush().await.expect("flush");
    mesh.cut("box2", false);
    next.tend().await;
    assert_eq!(next.in_step().len(), 3);
    next.release().await;
    mesh.cut("box0", true);
    mesh.cut("box1", true);
    let left = mesh.stamps("box2");
    mesh.cut("box0", false);
    assert_eq!(left, mesh.stamps("box0"));
    assert_eq!(left.len(), 215_000);
}
