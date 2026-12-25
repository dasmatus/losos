//! `/cluster/join` from a box and `/relay` from a local edge.

use losos_registrar::join;

use crate::boxes::{join_opts, paths, relayed, spoke_of, takes};
use crate::common::TempDir;
use crate::stub::{Graph, Seen, Stub};

#[tokio::test]
async fn join_and_relay_work_on_the_old_routes() {
    let edge = Stub::start(Graph::Missing, takes).await;
    let dir = TempDir::new("graph");
    join::run(join_opts(&dir, edge.base())).await.unwrap();
    let kept = std::fs::read_to_string(dir.join("swarm-token")).unwrap();
    assert_eq!(kept, "SWMTKN-1");
    assert_eq!(paths(edge.seen().old()), ["/cluster/join"]);

    let hub = Stub::start(Graph::Missing, takes).await;
    let spoke = spoke_of(hub.base()).await;
    hub.until(|seen| relayed(seen.old()) == 1).await;
    let calls = |seen: &Seen| {
        paths(seen.old())
            .iter()
            .filter(|path| **path == "/relay")
            .count()
    };
    let seen = hub.until(|seen| calls(seen) >= 4).await;
    assert_eq!(seen.graph(), 1);
    let file = spoke.dir().join("uplink-tunnel.json");
    let tunnel = || std::fs::read_to_string(&file).unwrap_or_default();
    assert!(spoke.wait_for(|| tunnel().contains("acme.mattbox")).await);
    spoke.shutdown().await;
}

#[tokio::test]
async fn join_and_relay_go_over_graphql() {
    let edge = Stub::start(Stub::serves(), takes).await;
    let dir = TempDir::new("graph");
    join::run(join_opts(&dir, edge.base())).await.unwrap();
    let kept = std::fs::read_to_string(dir.join("swarm-token")).unwrap();
    assert_eq!(kept, "SWMTKN-1");
    let seen = edge.seen();
    assert!(seen.old().is_empty(), "{:?}", seen.old());
    assert_eq!(seen.fields()[0].1["window_tz"], "Europe/Berlin");
    assert_eq!(seen.fields()[0].1.get("token"), None);

    let hub = Stub::start(Stub::serves(), takes).await;
    let spoke = spoke_of(hub.base()).await;
    let file = spoke.dir().join("uplink-tunnel.json");
    let tunnel = || std::fs::read_to_string(&file).unwrap_or_default();
    assert!(spoke.wait_for(|| tunnel().contains("acme.mattbox")).await);
    let routes = std::fs::read_to_string(spoke.dir().join("hub-routes.json")).unwrap();
    assert!(routes.contains("own.example"), "{routes}");
    let seen = hub.seen();
    assert_eq!(relayed(seen.fields()), 1);
    assert!(!paths(seen.old()).contains(&"/relay"), "{:?}", seen.old());
    spoke.shutdown().await;
}
