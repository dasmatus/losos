//! Deletes that are refused, and leave every copy where it is.

mod common;

use std::path::Path;
use std::sync::Arc;

use common::Running;
use losos_volumes::placing::Places;
use losos_volumes::record::Record;
use losos_volumes::relay::Hivemind;
use losos_volumes::writer::Writer;

async fn look(dir: &Path, name: &str) -> Places {
    let socket = dir.join(format!("{name}.volumes.sock"));
    Places::look(Hivemind(socket)).await.expect("it answers")
}

#[tokio::test]
async fn a_mounted_volume_is_not_deleted_from_another_box() {
    let dir = tempfile::tempdir().expect("dir");
    let one = Running::start(dir.path(), "one.local").await;
    let two = Running::start(dir.path(), "two.local").await;
    assert!(one.pair(&two).await.starts_with("ok"));
    let here = look(dir.path(), "one.local").await;
    let there = look(dir.path(), "two.local").await;
    let made = here.create("db", 16, 2).await.expect("create");
    let links = here.links(&made).into_iter().map(Arc::new).collect();
    let writer = Writer::open(made.clone(), "one.local", links).await;
    let writer = writer.expect("open");

    let refused = there.remove(&made).await.expect_err("mounted");
    assert_eq!(refused.to_string(), "one.local has it mounted");
    for places in [&here, &there] {
        assert_eq!(
            places.list().await.as_slice(),
            std::slice::from_ref(&made),
            "kept"
        );
    }
    let objects = std::fs::read_dir(&two.objects).map_or(0, Iterator::count);
    assert_eq!(objects, 0, "asking left nothing behind");
    writer.release().await;
    there.remove(&made).await.expect("let go");
    assert_eq!(here.list().await.len(), 0);
}

#[tokio::test]
async fn a_box_alone_deletes_nothing() {
    let dir = tempfile::tempdir().expect("dir");
    Running::start(dir.path(), "one.local").await;
    let places = look(dir.path(), "one.local").await;
    let alone = places.create("db", 16, 1).await.expect("create");
    // The same volume, had it copies on two boxes that are off.
    let boxes = ["off.local", "one.local", "out.local"];
    let wide = Record {
        boxes: boxes.map(Into::into).into(),
        ..alone.clone()
    };
    let refused = places.remove(&wide).await.expect_err("no majority");
    assert_eq!(refused.to_string(), "1 of its 3 boxes answer");
    assert_eq!(places.list().await.as_slice(), [alone], "kept");
}
