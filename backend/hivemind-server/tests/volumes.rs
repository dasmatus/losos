//! A volume's copies over real links: made on two paired boxes, written
//! through one, read through the other.

mod common;

use std::sync::Arc;

use common::Running;
use losos_volumes::link::Link as _;
use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::placing::Places;
use losos_volumes::relay::Relay;
use losos_volumes::writer::Writer;

#[tokio::test]
async fn a_volume_is_kept_on_paired_boxes() {
    let dir = tempfile::tempdir().expect("dir");
    let one = Running::start(dir.path(), "one.local").await;
    let two = Running::start(dir.path(), "two.local").await;
    Running::start(dir.path(), "loner.local").await;
    assert!(one.pair(&two).await.starts_with("ok"));

    let places = Places::look(&dir.path().join("one.local.volumes.sock"))
        .await
        .expect("one answers");
    let refused = places.create("db", 16, 3).await.expect_err("two boxes");
    assert!(refused.to_string().contains("only 2 can"), "{refused}");
    let made = places.create("db", 16, 2).await.expect("create");
    assert_eq!(made.boxes, ["one.local", "two.local"]);

    let writer = open(&places, &made).await;
    let block = vec![5; 4096];
    writer.write(vec![(3, block.clone())]).await.expect("write");
    writer.flush().await.expect("flush");
    writer.release().await;

    let there = Places::look(&dir.path().join("two.local.volumes.sock"))
        .await
        .expect("two answers");
    let found = there.find("db").await.expect("find").0.expect("there");
    assert_eq!(found, made);
    let reader = open(&there, &found).await;
    assert_eq!(reader.read(&[3]).await.expect("read"), [block]);

    let alone = Places::look(&dir.path().join("loner.local.volumes.sock"))
        .await
        .expect("loner answers");
    assert!(
        alone.find("db").await.expect("find").0.is_none(),
        "not paired"
    );
    let objects = std::fs::read_dir(&one.objects).map_or(0, Iterator::count);
    assert_eq!(objects, 0, "a volume is not one of the people's folders");
    reader.release().await;
    there.remove(&found).await.expect("remove");
    assert!(places.find("db").await.expect("find").0.is_none(), "gone");
}

async fn open(places: &Places, record: &losos_volumes::record::Record) -> Writer<Relay> {
    let links = places.links(record).into_iter().map(Arc::new).collect();
    let opened = Writer::open(record.clone(), &places.me.name, links).await;
    opened.expect("open")
}

#[tokio::test]
async fn a_box_that_missed_a_delete_drops_its_copy() {
    let dir = tempfile::tempdir().expect("dir");
    let one = Running::start(dir.path(), "one.local").await;
    let two = Running::start(dir.path(), "two.local").await;
    let late = Running::start(dir.path(), "late.local").await;
    for (shows, types) in [(&one, &two), (&one, &late), (&two, &late)] {
        assert!(shows.pair(types).await.starts_with("ok"));
    }
    let look = |name: &str| dir.path().join(format!("{name}.volumes.sock"));
    let places = Places::look(&look("one.local")).await.expect("one");
    let made = places.create("db", 16, 3).await.expect("create");

    let there = Places::look(&look("late.local")).await.expect("late");
    there.tidy().await;
    assert_eq!(there.list().await.len(), 1, "in use");

    for link in places.links(&made) {
        if link.box_name() == "late.local" {
            continue;
        }
        let volume = Holder {
            name: made.name.clone(),
            id: made.id.clone(),
            writer: "one.local".into(),
            epoch: 0,
        };
        let told = link.ask_soon(Request::Remove { volume }).await;
        assert!(matches!(told.expect("told").head, Reply::Done { .. }));
    }
    assert_eq!(there.list().await.as_slice(), [made], "one copy is left");
    there.tidy().await;
    assert!(there.list().await.is_empty(), "the leftover is gone");
}
