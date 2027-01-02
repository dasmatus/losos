//! What a volume may be called, and that a name means one volume.

use std::time::Duration;

use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::record::Record;
use serde_json::json;

use crate::hive::Hive;

#[tokio::test]
async fn two_boxes_that_make_one_name_at_once_end_with_one_volume() {
    let hive = Hive::new(2);
    let rival = Record::build()
        .name("mesh.db".into())
        .id("rival".into())
        .blocks(16_384)
        .boxes(vec!["box1".into()])
        .sealed(false)
        .done();
    *hive.rival().lock().expect("rival") = Some(rival);
    hive.create("mesh", "1").await.expect("the other one's");
    let named = json!({ "Name": "db" });
    let found = hive.call("mesh", "Get", &named).await.expect("one volume");
    assert_eq!(found["Volume"]["Status"]["boxes"], json!(["box1"]));
}

/// Each box got its copy on one of the two, and was refused by the other.
#[tokio::test]
async fn a_name_two_boxes_half_took_is_made_once_the_other_steps_back() {
    let hive = Hive::new(2);
    let rival = Record::build()
        .name("mesh.db".into())
        .id("rival".into())
        .blocks(16_384)
        .boxes(vec!["box1".into(), "box0".into()])
        .sealed(false)
        .done();
    *hive.rival().lock().expect("rival") = Some(rival);
    let other = hive.mesh().hosts()[1].clone();
    let steps_back = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let volume = Holder::build()
            .name("mesh.db".into())
            .id("rival".into())
            .writer("box1".into())
            .epoch(0)
            .done();
        other
            .shelf()
            .answer("box1", Request::Remove { volume }.into())
    });
    hive.create("mesh", "2").await.expect("made after all");
    let gone = steps_back.await.expect("the other box");
    assert!(matches!(*gone.head(), Reply::Done { .. }), "{gone:?}");
    for host in hive.mesh().hosts() {
        let name = "mesh.db".to_string();
        let found = host.shelf().answer("box0", Request::Find { name }.into());
        let Reply::Found { state: Some(state) } = found.head() else {
            panic!("no copy on {}", host.name());
        };
        assert_ne!(*state.record().id(), "rival");
    }
}

#[tokio::test]
async fn the_longest_name_works_in_every_account() {
    let hive = Hive::new(1);
    let opts = json!({ "size": "64M", "copies": "1" });
    let longest = json!({ "Name": "n".repeat(128), "Opts": opts });
    let made = hive.call("notshared", "Create", &longest).await;
    made.expect("made");
    let found = hive.call("notshared", "Get", &longest).await;
    found.expect("found");
    let longer = json!({ "Name": "n".repeat(129), "Opts": opts });
    let refused = hive.call("notshared", "Create", &longer).await;
    assert!(refused.expect_err("too long").contains("cannot name"));
}
