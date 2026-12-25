//! An edge whose GraphQL is there and does not answer: the old route is left
//! alone, since the edge may have done what it was asked.

use std::time::Duration;

use axum::http::StatusCode;
use losos_registrar::{announce, join};

use crate::boxes::{announce_opts, join_opts, takes};
use crate::common::TempDir;
use crate::stub::{Graph, Stub};

#[tokio::test]
async fn an_edge_that_is_down_is_asked_again_over_graphql_alone() {
    for status in [StatusCode::BAD_GATEWAY, StatusCode::SERVICE_UNAVAILABLE] {
        let edge = Stub::start(Graph::Fails(status), takes).await;
        let dir = TempDir::new("graph");
        let beats = tokio::spawn(announce::run(announce_opts(&dir, edge.base())));
        edge.until(|seen| seen.graph() >= 2).await;
        beats.abort();
        let joins = tokio::spawn(join::run(join_opts(&dir, edge.base())));
        let seen = edge.until(|seen| seen.graph() >= 4).await;
        assert!(!joins.is_finished());
        joins.abort();
        assert!(seen.old().is_empty(), "{:?}", seen.old());
    }
}

#[tokio::test]
async fn an_edge_that_hangs_is_asked_again_over_graphql_alone() {
    let edge = Stub::start(Graph::Hangs, takes).await;
    let dir = TempDir::new("graph");
    let task = tokio::spawn(announce::run(announce_opts(&dir, edge.base())));
    edge.until(|seen| seen.graph() == 1).await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(11)).await;
    tokio::time::resume();
    let seen = edge.until(|seen| seen.graph() == 2).await;
    task.abort();
    assert!(seen.old().is_empty(), "{:?}", seen.old());
}
