use crate::{Reply, Request, SwarmJoin, SwarmStatus};
use alloc::format;
use serde_json::json;

#[test]
fn no_key_shows_in_a_log() {
    let join = SwarmJoin {
        managers: ["192.168.1.2:2377".into()].into(),
        worker_token: "SECRET-worker".into(),
        manager_token: "SECRET-manager".into(),
    };
    let ask = Request {
        method: "POST",
        path: "/swarm/unlock".into(),
        body: Some(json!({ "UnlockKey": "SECRET-key" })),
    };
    let answer = Reply {
        status: 200,
        body: json!({ "UnlockKey": "SECRET-key" }),
    };
    let mut status = SwarmStatus::idle(None);
    status.worker_token = Some("SECRET-worker".into());
    let shown = format!("{join:?} {ask:?} {answer:?} {status:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    assert!(shown.contains("/swarm/unlock"), "{shown}");
}
