//! Boxes one edge gateway listed to each other, paired by no code: they keep
//! copies of sealed volumes for each other and reach nothing else.

mod boxes;
#[path = "../common/mod.rs"]
mod common;

use boxes::Boxes;
use common::Running;
use losos_volumes::link::Link as _;
use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::placing::Places;

#[tokio::test]
async fn listed_boxes_keep_copies_for_each_other() {
    let dir = tempfile::tempdir().expect("dir");
    let dir = dir.path();
    let _boxes = Boxes::listed(dir, &["one.local", "two.local", "six.local"]).await;
    let one = Boxes::look(dir, "one.local").await;
    let open = one.create("notshared.db", 16, 3, false).await;
    let open = open.expect_err("they could read it").to_string();
    assert!(open.contains("only 1 can"), "{open}");

    let made = one.create("notshared.db", 16, 3, true).await.expect("made");
    let block = vec![7; 4096];
    let writer = Boxes::open(&one, &made).await;
    writer.write(vec![(3, block.clone())]).await.expect("write");
    writer.flush().await.expect("flush");
    assert_eq!(writer.in_step().len(), 3);
    writer.release().await;
    let filed = ["pool.one.local.notshared.db.volume"];
    assert_eq!(Boxes::files(dir, "two.local"), filed);

    // The same name on another box is another volume.
    let two = Boxes::look(dir, "two.local").await;
    assert!(two.find("notshared.db").await.expect("find").0.is_none());
    let other = two.create("notshared.db", 16, 3, true).await.expect("made");
    let writer = Boxes::open(&two, &other).await;
    assert_eq!(writer.read(&[3]).await.expect("read"), [Vec::<u8>::new()]);
    writer.release().await;
    let there = one.find("notshared.db").await.expect("find").0;
    assert_eq!(there.as_ref(), Some(&made));

    let survey = one.survey().await;
    assert_eq!(survey.volumes().len(), 1, "{survey:?}");
    assert_eq!(survey.volumes()[0].current().len(), 3, "{survey:?}");

    one.remove(&made).await.expect("removed");
    assert_eq!(
        Boxes::files(dir, "one.local"),
        ["pool.two.local.notshared.db.volume"]
    );
    assert_eq!(two.find("notshared.db").await.expect("find").0, Some(other));
}

#[tokio::test]
async fn a_listed_box_reaches_nothing_that_is_not_its_own() {
    let dir = tempfile::tempdir().expect("dir");
    let dir = dir.path();
    let boxes = Boxes::listed(dir, &["one.local", "sly.local"]).await;
    let one = Boxes::look(dir, "one.local").await;
    let made = one.create("notshared.db", 16, 2, true).await.expect("made");
    one.create("mesh.db", 16, 1, false).await.expect("made");

    let sly = Boxes::look(dir, "sly.local").await;
    assert_eq!(sly.list().await.len(), 1, "the copy it was given");
    let link = sly.link("one.local");
    let volume = |name: &str| {
        Holder::build()
            .name(name.into())
            .id(made.id().clone())
            .writer("sly.local".into())
            .epoch(9)
            .done()
    };
    for name in ["notshared.db", "mesh.db", "pool.one.local.notshared.db"] {
        let find = Request::Find { name: name.into() };
        let found = link.ask_soon(find).await.expect("an answer");
        assert_eq!(*found.head(), Reply::Found { state: None }, "{name}");
        let promise = Request::Promise {
            volume: volume(name),
            over: 0,
        };
        let told = link.ask_soon(promise).await.expect("an answer");
        assert_eq!(*told.head(), Reply::Missing, "{name}");
        let remove = Request::Remove {
            volume: volume(name),
        };
        let told = link.ask_soon(remove).await.expect("an answer");
        assert!(!matches!(told.head(), Reply::Done { .. }), "{told:?}");
    }
    assert_eq!(
        Boxes::files(dir, "one.local"),
        ["mesh.db.volume", "notshared.db.volume"]
    );

    // Nothing of what paired boxes do for each other.
    assert_eq!(boxes.all()[0].running().ask("peers").await, "ok");
    assert!(boxes.all()[0]
        .running()
        .ask("pooled")
        .await
        .contains("sly.local"));
    assert_eq!(boxes.all()[0].running().ask("say\tab12\tbeef").await, "ok");
    assert_eq!(
        boxes.all()[1].running().ask("hear\tab12").await,
        "ok",
        "it heard nothing"
    );
    let objects = std::fs::read_dir(boxes.all()[1].running().objects()).map_or(0, Iterator::count);
    assert_eq!(objects, 0, "a volume leaves nothing of a person's files");
}

#[tokio::test]
async fn a_box_leaves_with_its_gateways_word_and_pairing_stays() {
    let dir = tempfile::tempdir().expect("dir");
    let dir = dir.path();
    let boxes = Boxes::listed(dir, &["one.local", "two.local", "six.local"]).await;
    let [one, two, _] = boxes.all() else {
        panic!("three");
    };
    assert!(one.running().pair(two.running()).await.starts_with("ok"));
    let listed = one.running().ask("pooled").await;
    assert_eq!(listed.split('\t').nth(1), Some("six.local"), "{listed}");
    assert!(!listed.contains("two.local"), "{listed}");
    let names = |places: &Places| -> Vec<String> {
        let names = places.reached().map(|about| about.name().clone());
        names.collect()
    };
    let there = names(&Boxes::look(dir, "one.local").await);
    assert_eq!(there, ["one.local", "two.local", "six.local"]);
    one.list(&[]).await;
    assert_eq!(one.running().ask("pooled").await, "ok");
    let there = names(&Boxes::look(dir, "one.local").await);
    assert_eq!(there, ["one.local", "two.local"], "paired by a code");
}

#[tokio::test]
async fn the_gateways_list_comes_and_goes_on_the_control_socket() {
    let dir = tempfile::tempdir().expect("dir");
    let one = Running::start(dir.path(), "one.local").await;
    let two = Running::start(dir.path(), "two.local").await;
    let card = two.ask("card").await;
    let card = card.strip_prefix("ok\t").expect("a card");
    let gateway = "ab".repeat(16);
    assert_eq!(one.ask(&format!("pool\t{gateway}\t{card}")).await, "ok");
    let told = one.ask("pooled").await;
    assert!(told.starts_with("ok\ttwo.local\tws://two.local:"), "{told}");
    assert_eq!(one.ask(&format!("pool\t{}", "cd".repeat(16))).await, "ok");
    assert_eq!(one.ask("pooled").await, told, "another gateway's word");
    assert_eq!(one.ask(&format!("pool\t{gateway}")).await, "ok");
    assert_eq!(one.ask("pooled").await, "ok");
    let own = one.ask("card").await;
    let own = own.strip_prefix("ok\t").expect("a card").to_string();
    assert_eq!(one.ask(&format!("pool\t{gateway}\t{own}")).await, "ok");
    assert_eq!(one.ask("pooled").await, "ok", "itself is no other box");
}
