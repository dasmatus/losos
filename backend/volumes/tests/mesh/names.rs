//! What a volume may be called, and that a name means one volume.

use losos_volumes::record::Record;
use serde_json::json;

use crate::hive::Hive;

#[tokio::test]
async fn two_boxes_that_make_one_name_at_once_end_with_one_volume() {
    let hive = Hive::new(2);
    let rival = Record {
        name: "mesh.db".into(),
        id: "rival".into(),
        blocks: 16_384,
        boxes: vec!["box1".into()],
    };
    *hive.rival.lock().expect("rival") = Some(rival);
    hive.create("mesh", "1").await.expect("the other one's");
    let named = json!({ "Name": "db" });
    let found = hive.call("mesh", "Get", &named).await.expect("one volume");
    assert_eq!(found["Volume"]["Status"]["boxes"], json!(["box1"]));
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
