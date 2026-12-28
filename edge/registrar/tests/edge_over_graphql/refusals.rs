//! A refusal means the same over GraphQL and on the old route.

use losos_registrar::{announce, join};
use serde_json::{json, Value};

use crate::boxes::{announce_opts, join_opts, paths, spoke_of, takes};
use crate::common::TempDir;
use crate::stub::{Graph, Seen, Stub};

/// An edge that refuses everything it is asked with one status.
fn taken(_path: &str, _body: &Value) -> (u16, Value) {
    (409, json!({ "error": "hostname already taken" }))
}

fn not_cleared(path: &str, body: &Value) -> (u16, Value) {
    match path {
        "/relay" | "/cluster/join" => (403, json!({ "error": "not cleared for the mesh" })),
        _ => takes(path, body),
    }
}

fn starting(_path: &str, _body: &Value) -> (u16, Value) {
    (503, json!({ "error": "the mesh is not up" }))
}

/// Takes a register and then does not know the box.
fn forgets(path: &str, body: &Value) -> (u16, Value) {
    match path {
        "/heartbeat" => (404, json!({ "error": "unknown appliance; re-register" })),
        _ => takes(path, body),
    }
}

/// The routes called, whichever way.
fn called(seen: &Seen) -> Vec<&str> {
    let calls = if seen.old().is_empty() {
        seen.fields()
    } else {
        seen.old()
    };
    paths(calls)
}

#[tokio::test]
async fn a_hostname_that_is_taken_is_left_for_lososd() {
    for graph in [Graph::Missing, Stub::serves()] {
        let edge = Stub::start(graph, taken).await;
        let dir = TempDir::new("graph");
        let task = tokio::spawn(announce::run(announce_opts(&dir, edge.base())));
        edge.until(|_| dir.join("refused").exists()).await;
        edge.until(|_| {
            std::fs::read_to_string(dir.join("refused")).unwrap() == "mattbox.example\n"
        })
        .await;
        task.abort();
        assert_eq!(called(&edge.seen()), ["/register"]);
    }
}

#[tokio::test]
async fn an_edge_that_forgot_the_box_is_registered_with_again() {
    for graph in [Graph::Missing, Stub::serves()] {
        let edge = Stub::start(graph, forgets).await;
        let dir = TempDir::new("graph");
        let task = tokio::spawn(announce::run(announce_opts(&dir, edge.base())));
        let seen = edge.until(|seen| called(seen).len() >= 3).await;
        task.abort();
        assert_eq!(called(&seen)[..3], ["/register", "/heartbeat", "/register"]);
    }
}

#[tokio::test]
async fn a_refused_join_ends_and_an_edge_that_starts_is_asked_again() {
    for graph in [Graph::Missing, Stub::serves()] {
        let edge = Stub::start(graph.clone(), not_cleared).await;
        let dir = TempDir::new("graph");
        let fault = join::run(join_opts(&dir, edge.base())).await.unwrap_err();
        let said = fault.to_string();
        assert!(
            said.contains("403") && said.contains("not cleared"),
            "{said}"
        );
        assert_eq!(called(&edge.seen()), ["/cluster/join"]);

        let edge = Stub::start(graph, starting).await;
        let task = tokio::spawn(join::run(join_opts(&dir, edge.base())));
        edge.until(|seen| called(seen).len() >= 2).await;
        assert!(!task.is_finished());
        task.abort();
    }
}

#[tokio::test]
async fn a_hub_that_refuses_the_relay_gets_no_tunnel() {
    for graph in [Graph::Missing, Stub::serves()] {
        let hub = Stub::start(graph, not_cleared).await;
        let spoke = spoke_of(hub.base()).await;
        let relays = |calls: &[(String, Value)]| {
            let paths = paths(calls);
            paths.iter().filter(|path| **path == "/relay").count()
        };
        hub.until(|seen| relays(seen.old()) + relays(seen.fields()) >= 3)
            .await;
        assert!(!spoke.dir().join("uplink-tunnel.json").exists());
        spoke.shutdown().await;
    }
}
