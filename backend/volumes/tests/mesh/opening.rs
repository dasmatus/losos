//! Boxes that go off while a volume is being opened.

use std::time::Duration;

use losos_volumes::message::{Reply, Request};
use losos_volumes::writer::Lost;

use crate::common::Mesh;

#[tokio::test(start_paused = true)]
async fn an_opening_that_loses_its_majority_ends_and_lets_go() {
    let mesh = Mesh::leased(5, Duration::from_secs(3600));
    for name in ["box1", "box2", "box3"] {
        mesh.fade(name);
    }
    let opened = tokio::time::timeout(Duration::from_secs(60), mesh.open("box0")).await;
    let error = opened.expect("it ends").err().expect("no majority");
    assert!(error.to_string().contains("out of reach"), "{error:#}");

    // The boxes still there wait for nobody, long before the lease ends.
    let name = mesh.record().name().clone();
    for host in [&mesh.hosts()[0], &mesh.hosts()[4]] {
        let find = Request::Find { name: name.clone() };
        let Reply::Found { state: Some(state) } =
            host.shelf().answer("box4", find.into()).into_head()
        else {
            panic!("no copy on {}", host.name());
        };
        assert_eq!(*state.writer(), None, "{}", *host.name());
    }
}

#[tokio::test(start_paused = true)]
async fn a_writer_without_its_majority_is_noticed_and_can_be_given_up() {
    let mesh = Mesh::new(3);
    let writer = std::sync::Arc::new(mesh.open("box0").await.expect("open"));
    let calm = tokio::time::timeout(Duration::from_secs(120), writer.stalled()).await;
    assert!(calm.is_err(), "nothing is wrong yet");

    mesh.cut("box1", true);
    mesh.cut("box2", true);
    let block = vec![(1, Mesh::block(1))];
    writer.write(block).await.expect("gathers");
    let waiting = tokio::spawn({
        let writer = writer.clone();
        async move { writer.flush().await }
    });
    let stalled = tokio::time::timeout(Duration::from_secs(60), writer.stalled()).await;
    stalled.expect("noticed");
    writer.give_up();
    assert_eq!(waiting.await.expect("task"), Err(Lost));
}
