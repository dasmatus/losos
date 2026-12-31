//! A volume's copies over real links: made on two paired boxes, written
//! through one, read through the other.

mod common;

use std::sync::Arc;

use common::Running;
use losos_volumes::kept::Health;
use losos_volumes::link::Link as _;
use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::placing::Places;
use losos_volumes::relay::{Hivemind, Relay};
use losos_volumes::survey::Survey;
use losos_volumes::writer::Writer;

#[tokio::test]
async fn a_volume_is_kept_on_paired_boxes() {
    let dir = tempfile::tempdir().expect("dir");
    let one = Running::start(dir.path(), "one.local").await;
    let two = Running::start(dir.path(), "two.local").await;
    Running::start(dir.path(), "loner.local").await;
    assert!(one.pair(&two).await.starts_with("ok"));

    let places = Places::look(Hivemind::new(dir.path().join("one.local.volumes.sock")))
        .await
        .expect("one answers");
    let refused = places
        .create("db", 16, 3, false)
        .await
        .expect_err("two boxes");
    assert!(refused.to_string().contains("only 2 can"), "{refused}");
    let made = places.create("db", 16, 2, false).await.expect("create");
    assert_eq!(*made.boxes(), ["one.local", "two.local"]);

    let writer = open(&places, &made).await;
    let block = vec![5; 4096];
    writer.write(vec![(3, block.clone())]).await.expect("write");
    writer.flush().await.expect("flush");
    writer.release().await;

    let there = Places::look(Hivemind::new(dir.path().join("two.local.volumes.sock")))
        .await
        .expect("two answers");
    let found = there.find("db").await.expect("find").0.expect("there");
    assert_eq!(found, made);
    let reader = open(&there, &found).await;
    assert_eq!(reader.read(&[3]).await.expect("read"), [block]);

    let alone = Places::look(Hivemind::new(dir.path().join("loner.local.volumes.sock")))
        .await
        .expect("loner answers");
    assert!(
        alone.find("db").await.expect("find").0.is_none(),
        "not paired"
    );
    let objects = std::fs::read_dir(one.objects()).map_or(0, Iterator::count);
    assert_eq!(objects, 0, "a volume is not one of the people's folders");
    reader.release().await;
    there.remove(&found).await.expect("remove");
    assert!(places.find("db").await.expect("find").0.is_none(), "gone");
}

async fn open(places: &Places, record: &losos_volumes::record::Record) -> Writer<Relay> {
    let links = places.links(record).into_iter().map(Arc::new).collect();
    let opened = Writer::open(record.clone(), places.me().name(), links).await;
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
    let places = Places::look(Hivemind::new(look("one.local")))
        .await
        .expect("one");
    let made = places.create("db", 16, 3, false).await.expect("create");

    let there = Places::look(Hivemind::new(look("late.local")))
        .await
        .expect("late");
    there.tidy().await;
    assert_eq!(there.list().await.len(), 1, "in use");

    for link in places.links(&made) {
        if link.box_name() == "late.local" {
            continue;
        }
        let volume = Holder::build()
            .name(made.name().clone())
            .id(made.id().clone())
            .writer("one.local".into())
            .epoch(0)
            .done();
        let told = link.ask_soon(Request::Remove { volume }).await;
        assert!(matches!(*told.expect("told").head(), Reply::Done { .. }));
        if link.box_name() == "one.local" {
            // One box of three that deleted it is not the mesh's word.
            there.tidy().await;
            assert_eq!(
                there.list().await.as_slice(),
                std::slice::from_ref(&made),
                "kept"
            );
        }
    }
    assert_eq!(there.list().await.as_slice(), [made], "one copy is left");
    there.tidy().await;
    assert!(there.list().await.is_empty(), "the leftover is gone");
}

#[tokio::test]
async fn paired_boxes_tell_the_same_of_their_storage() {
    let dir = tempfile::tempdir().expect("dir");
    let one = Running::start(dir.path(), "one.local").await;
    let two = Running::start(dir.path(), "two.local").await;
    assert!(one.pair(&two).await.starts_with("ok"));
    let look = |name: &str| dir.path().join(format!("{name}.volumes.sock"));
    let places = Places::look(Hivemind::new(look("one.local")))
        .await
        .expect("one");
    places
        .create("mesh.db", 16, 2, false)
        .await
        .expect("create");

    let here = Places::look(Hivemind::new(look("one.local")))
        .await
        .expect("one");
    let here = here.survey().await;
    let there = Places::look(Hivemind::new(look("two.local")))
        .await
        .expect("two");
    let there = there.survey().await;
    assert_eq!(here.state(), Health::Ready);
    assert_eq!(*here.volumes(), *there.volumes());
    let names = |survey: &Survey| -> Vec<String> {
        survey
            .boxes()
            .iter()
            .map(|part| part.name().clone())
            .collect()
    };
    assert_eq!(names(&here), ["one.local", "two.local"]);
    assert_eq!(names(&here), names(&there));
    assert!(here.used() > 0, "{here:?}");
    assert_eq!(here.total(), here.free() + here.used());
    assert!(here.room() <= here.free() / 2, "every piece is kept twice");
    assert_eq!(*here.volumes()[0].current(), ["one.local", "two.local"]);
}

#[tokio::test]
async fn a_damaged_copy_hides_neither_its_volume_nor_its_box() {
    let dir = tempfile::tempdir().expect("dir");
    let one = Running::start(dir.path(), "one.local").await;
    let two = Running::start(dir.path(), "two.local").await;
    assert!(one.pair(&two).await.starts_with("ok"));
    let look = dir.path().join("one.local.volumes.sock");
    let places = Places::look(Hivemind::new(look)).await.expect("one");
    let good = places
        .create("mesh.good", 16, 2, false)
        .await
        .expect("create");

    let record = good.with_name("mesh.torn".into()).with_id("torn".into());
    let here = places.links(&record).remove(0);
    let made = here.ask_soon(Request::Create { record }).await;
    assert!(matches!(*made.expect("made").head(), Reply::Done { .. }));
    let torn = dir.path().join("two.local.volumes/mesh.torn.volume");
    std::fs::write(torn, vec![b'x'; 8192]).expect("damage");

    let survey = places.survey().await;
    assert!(
        survey.boxes().iter().all(losos_volumes::survey::Part::on),
        "{survey:?}"
    );
    let [good, torn] = survey.volumes().as_slice() else {
        panic!("both are listed: {survey:?}");
    };
    assert_eq!(
        (good.name().as_str(), good.state()),
        ("good", Health::Ready)
    );
    assert_eq!(
        (torn.name().as_str(), torn.state()),
        ("torn", Health::Stalled)
    );
    assert_eq!(*torn.current(), ["one.local"]);
    assert_eq!(survey.state(), Health::Stalled);
}
