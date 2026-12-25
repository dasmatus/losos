//! The announce loop: one register, then heartbeats.

use std::time::Duration;

use losos_registrar::announce;
use serde_json::json;

use crate::boxes::{announce_opts, paths, takes};
use crate::common::{TempDir, GOOD_TOKEN};
use crate::stub::{Graph, Stub};

#[tokio::test]
async fn an_edge_with_only_the_old_routes_serves_the_announce_loop() {
    let edge = Stub::start(Graph::Missing, takes).await;
    let dir = TempDir::new("graph");
    let task = tokio::spawn(announce::run(announce_opts(&dir, edge.base())));
    let seen = edge.until(|seen| seen.old().len() >= 5).await;
    assert_eq!(seen.graph(), 1, "asked once, by the register");
    assert_eq!(
        paths(seen.old())[..3],
        ["/register", "/heartbeat", "/heartbeat"]
    );
    assert_eq!(seen.old()[0].1["token"], GOOD_TOKEN);

    // An hour on, the edge may have been updated: asked once more.
    tokio::time::pause();
    tokio::time::advance(Duration::from_hours(1)).await;
    tokio::time::resume();
    let beats = edge.until(|seen| seen.graph() == 2).await.old().len();
    let seen = edge.until(|seen| seen.old().len() >= beats + 4).await;
    assert_eq!(seen.graph(), 2);
    task.abort();
    let kept = std::fs::read_to_string(dir.join("candidates")).unwrap();
    assert_eq!(kept, "standby-key\n");
}

#[tokio::test]
async fn an_edge_with_graphql_never_sees_the_old_announce_routes() {
    let edge = Stub::start(Stub::serves(), takes).await;
    let dir = TempDir::new("graph");
    let task = tokio::spawn(announce::run(announce_opts(&dir, edge.base())));
    let seen = edge.until(|seen| seen.fields().len() >= 4).await;
    task.abort();
    assert!(seen.old().is_empty(), "{:?}", seen.old());
    assert_eq!(
        paths(seen.fields())[..3],
        ["/register", "/heartbeat", "/heartbeat"]
    );
    assert_eq!(seen.fields()[0].1, json!({ "hostname": "mattbox.example" }));
    assert_eq!(*seen.who(), ("mattbox".to_string(), GOOD_TOKEN.to_string()));
    let kept = std::fs::read_to_string(dir.join("candidates")).unwrap();
    assert_eq!(kept, "standby-key\n");
}
