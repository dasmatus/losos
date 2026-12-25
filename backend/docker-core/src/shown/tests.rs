use crate::{Reply, Request, SwarmJoin, SwarmStatus};
use alloc::format;
use serde_json::json;

#[test]
fn no_key_shows_in_a_log() {
    let join = SwarmJoin::build()
        .managers(["192.168.1.2:2377".into()].into())
        .worker_token("SECRET-worker".into())
        .manager_token("SECRET-manager".into())
        .done();
    let ask = Request::build()
        .method("POST")
        .path("/swarm/unlock".into())
        .body(Some(json!({ "UnlockKey": "SECRET-key" })))
        .done();
    let answer = Reply::new(200, json!({ "UnlockKey": "SECRET-key" }));
    let mut status = SwarmStatus::idle(None);
    status.set_worker_token(Some("SECRET-worker".into()));
    let shown = format!("{join:?} {ask:?} {answer:?} {status:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    assert!(shown.contains("/swarm/unlock"), "{shown}");
}
