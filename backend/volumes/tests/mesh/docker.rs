//! What Docker may and may not do to volumes through the plugin.

use serde_json::json;
use std::os::unix::fs::{symlink, MetadataExt as _};

use tokio::net::UnixStream;

use crate::hive::Hive;

#[tokio::test]
async fn an_account_never_reaches_anothers_volume() {
    let hive = Hive::new(3);
    let named = json!({ "Name": "db" });
    hive.create("notshared", "3").await.expect("the owner's");
    let get = hive.call("mesh", "Get", &named).await;
    assert!(get.expect_err("not its own").contains("no such volume"));
    let list = hive.call("mesh", "List", &json!({})).await.expect("list");
    assert_eq!(list["Volumes"], json!([]));

    // The same name is another volume, so deleting it leaves the first.
    hive.create("mesh", "1").await.expect("its own");
    hive.call("mesh", "Remove", &named).await.expect("deleted");
    let kept = hive.call("notshared", "Get", &named).await.expect("kept");
    assert_eq!(kept["Volume"]["Status"]["copies"], 3);
    assert_eq!(kept["Volume"]["Name"], "db");

    let folder = hive.run().join("root/notshared");
    let folder = std::fs::metadata(folder).expect("folder");
    assert_eq!(folder.mode() & 0o777, 0o710, "only its Docker may enter");
    let me = std::fs::metadata("/proc/self").expect("this process");
    assert_eq!(folder.uid(), me.uid(), "and not change it");
    for bad in ["../mesh", "..", "a/b"] {
        let path = hive
            .call("notshared", "Path", &json!({ "Name": bad }))
            .await;
        assert!(path.is_err(), "{bad}");
    }
}

#[tokio::test]
async fn a_volume_no_code_could_open_is_not_made() {
    let hive = Hive::new(3);
    std::fs::remove_file(hive.run().join("code")).expect("no code yet");
    let refused = hive.create("notshared", "3").await.expect_err("no key");
    assert!(refused.contains("no recovery code"), "{refused}");
    let list = hive.call("notshared", "List", &json!({})).await;
    assert_eq!(list.expect("list")["Volumes"], json!([]));
    hive.create("mesh", "3").await.expect("not sealed");
}

#[tokio::test]
async fn a_volume_on_a_box_that_is_off_gets_no_empty_stand_in() {
    let hive = Hive::new(3);
    hive.create("mesh", "3").await.expect("made");
    hive.mesh().cut("box2", true);
    hive.create("mesh", "3").await.expect("two copies tell");
    let named = json!({ "Name": "db" });
    hive.call("mesh", "Remove", &named).await.expect("deleted");

    let refused = hive.create("mesh", "1").await.expect_err("may be there");
    assert!(refused.contains("does not answer: box2"), "{refused}");
    // Three copies were not all on the one box that is off.
    let refused = hive.create("mesh", "3").await.expect_err("too few boxes");
    assert!(!refused.contains("may be on a box"), "{refused}");
    hive.mesh().cut("box2", false);
    hive.create("mesh", "1").await.expect("every box was asked");
}

#[tokio::test]
async fn a_mount_that_fails_leaves_nothing_listening() {
    let hive = Hive::new(1);
    hive.create("mesh", "1").await.expect("made");
    // The tests have no kernel disk to connect.
    let given = json!({ "Name": "db", "ID": "one" });
    let failed = hive.call("mesh", "Mount", &given).await;
    failed.expect_err("no disk");
    let socket = hive.run().join("disk.sock");
    assert!(socket.exists(), "it got as far as the disk");
    tokio::task::yield_now().await;
    assert!(UnixStream::connect(&socket).await.is_err(), "still served");
    let named = json!({ "Name": "db" });
    hive.call("mesh", "Remove", &named).await.expect("let go");
}

#[tokio::test]
async fn a_volume_is_never_mounted_through_a_link() {
    let hive = Hive::new(1);
    hive.create("mesh", "1").await.expect("made");
    let elsewhere = hive.run().join("elsewhere");
    std::fs::create_dir(&elsewhere).expect("folder");
    symlink(&elsewhere, hive.run().join("root/mesh/db")).expect("link");
    let given = json!({ "Name": "db", "ID": "one" });
    let failed = hive.call("mesh", "Mount", &given).await;
    let said = failed.expect_err("a link");
    assert!(said.contains("no folder at"), "{said}");
    assert!(!hive.run().join("disk.sock").exists(), "no disk was made");
}

#[tokio::test]
async fn an_account_that_was_switched_off_is_refused() {
    let hive = Hive::new(1);
    hive.create("mesh", "1").await.expect("made");
    hive.mounts().dismiss("mesh");
    let named = json!({ "Name": "db" });
    let refused = hive.call("mesh", "Remove", &named).await;
    assert!(refused.expect_err("off").contains("switched off"));
    let list = hive.call("notshared", "List", &json!({})).await;
    list.expect("the other account goes on");
}
