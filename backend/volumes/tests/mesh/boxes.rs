//! A volume on boxes in memory: writes reach a majority, a box that comes
//! back catches up, and a writer that lost its place changes nothing.

use losos_volumes::message::{Holder, Reply, Request};

use crate::common::Mesh;

#[tokio::test(start_paused = true)]
async fn what_was_flushed_outlives_the_writers_box() {
    let mesh = Mesh::new(3);
    let writer = mesh.open("box0").await.expect("open");
    writer
        .write(vec![(1, Mesh::block(7))])
        .await
        .expect("write");
    writer.flush().await.expect("flush");
    mesh.cut("box0", true);

    let refused = mesh.open("box1").await.err().expect("still leased");
    assert!(refused.to_string().contains("box0 has it mounted"));
    Mesh::lease_ends();
    let next = mesh.open("box1").await.expect("open elsewhere");
    assert_eq!(next.read(&[1]).await.expect("read"), [Mesh::block(7)]);

    // The first writer, back but too late, is told so and changes nothing.
    mesh.cut("box0", false);
    writer
        .write(vec![(1, Mesh::block(9))])
        .await
        .expect("gathers");
    assert!(writer.flush().await.is_err(), "fenced off");
    assert_eq!(next.read(&[1]).await.expect("read"), [Mesh::block(7)]);
}

#[tokio::test(start_paused = true)]
async fn a_box_that_was_off_catches_up_and_can_take_over() {
    let mesh = Mesh::new(3);
    let writer = mesh.open("box0").await.expect("open");
    writer
        .write(vec![(1, Mesh::block(1)), (2, Mesh::block(2))])
        .await
        .expect("write");
    writer.flush().await.expect("flush");
    mesh.cut("box2", true);
    writer
        .write(vec![(1, Mesh::block(3)), (5, Mesh::block(5))])
        .await
        .expect("write");
    writer.flush().await.expect("two are a majority");
    assert_eq!(writer.in_step(), ["box0", "box1"]);

    mesh.cut("box2", false);
    writer.tend().await;
    assert_eq!(writer.in_step(), ["box0", "box1", "box2"]);
    writer.release().await;
    mesh.cut("box0", true);
    let next = mesh.open("box2").await.expect("open");
    let read = next.read(&[1, 2, 5, 6]).await.expect("read");
    assert_eq!(
        read,
        [Mesh::block(3), Mesh::block(2), Mesh::block(5), vec![]]
    );
}

#[tokio::test(start_paused = true)]
async fn a_flush_waits_for_a_majority() {
    let mesh = Mesh::new(3);
    let writer = std::sync::Arc::new(mesh.open("box0").await.expect("open"));
    mesh.cut("box1", true);
    mesh.cut("box2", true);
    writer
        .write(vec![(4, Mesh::block(4))])
        .await
        .expect("write");
    let waiting = tokio::spawn({
        let writer = writer.clone();
        async move { writer.flush().await }
    });
    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    assert!(!waiting.is_finished(), "one copy is no majority");
    mesh.cut("box2", false);
    waiting.await.expect("task").expect("flush");
    assert_eq!(writer.in_step(), ["box0", "box2"]);
}

#[tokio::test(start_paused = true)]
async fn a_copy_promised_elsewhere_comes_back_to_the_real_writer() {
    let mesh = Mesh::new(3);
    let writer = mesh.open("box0").await.expect("open");
    mesh.steal("box2", "box1");
    writer.tend().await;
    assert_eq!(writer.in_step(), ["box0", "box1"], "it keeps its majority");
    Mesh::lease_ends();
    writer.tend().await;
    writer
        .write(vec![(1, Mesh::block(1))])
        .await
        .expect("write");
    writer.flush().await.expect("flush");
    assert_eq!(writer.in_step(), ["box0", "box1", "box2"]);
}

#[test]
fn a_deleted_volume_stays_deleted() {
    let mesh = Mesh::new(1);
    let ask = |asked: Request| {
        mesh.hosts()[0]
            .shelf()
            .answer("box0", asked.into())
            .into_head()
    };
    let id = mesh.record().id().clone();
    let deleted = || ask(Request::Deleted { id: id.clone() });
    assert_eq!(deleted(), Reply::Missing);

    let volume = Holder::build()
        .name(mesh.record().name().clone())
        .id(id.clone())
        .writer("box0".into())
        .epoch(0)
        .done();
    assert!(matches!(
        ask(Request::Remove { volume }),
        Reply::Done { .. }
    ));
    assert!(matches!(deleted(), Reply::Done { .. }));
    // A writer that missed the delete cannot bring it back as an empty one.
    let record = mesh.record().clone();
    assert!(matches!(
        ask(Request::Create { record }),
        Reply::Refused { .. }
    ));
}
