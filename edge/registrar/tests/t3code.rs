//! T3 Code on a running edge (`losos_registrar::t3code`): which boxes get a
//! tunnel service, and what `POST /t3code` tells each of them.

use serde_json::{json, Value};

pub mod common;
use common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use losos_registrar::t3code::T3Opts;

fn tenants() -> [TenantSpec; 2] {
    [
        TenantSpec::new("den", "den.example.test", GOOD_TOKEN),
        TenantSpec::new("attic", "attic.example.test", OTHER_TOKEN),
    ]
}

/// An edge with both boxes registered, whose T3 Code runs agents on `den`
/// alone.
async fn edge() -> Edge {
    let edge = Edge::start_custom("t3code", &tenants(), |opts, dir| {
        let boxes = vec!["den".to_string()];
        let status = Some(dir.join("status.json"));
        let t3code = T3Opts::new(dir.join("door.sock"), boxes, (26990, 26999), status);
        opts.set_t3code(Some(t3code.expect("options")));
    })
    .await;
    for tenant in tenants() {
        let token = tenant.token().as_deref().expect("a token");
        let answer = edge.register(tenant.id(), tenant.hostname(), token).await;
        assert_eq!(answer.0, 200, "{}", answer.1);
    }
    edge
}

async fn ask(edge: &Edge, id: &str, token: &str) -> (u16, Value) {
    let body = json!({ "appliance_id": id, "token": token });
    let (status, text) = edge.post("/t3code", body).await;
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

#[tokio::test]
async fn a_listed_box_hears_of_the_sign_in_and_its_own_share() {
    let edge = edge().await;
    // No hivemind in the heartbeat, which failover needs and this does not.
    let beat = json!({ "appliance_id": "den", "token": GOOD_TOKEN, "load": 42 });
    assert_eq!(edge.post("/heartbeat", beat).await.0, 204);
    let waiting = r#"{"state":"waiting","code":"ABCD-1234"}"#;
    std::fs::write(edge.dir().join("status.json"), waiting).expect("write");

    let (status, mut told) = ask(&edge, "den", GOOD_TOKEN).await;
    assert_eq!(status, 200);
    let age = told["box"]["loadAgeSeconds"].take();
    assert!(age.as_u64().is_some_and(|age| age < 90), "{age}");
    let wanted = json!({
        "hosted": true, "state": "waiting", "code": "ABCD-1234",
        "box": { "load": 42, "loadAgeSeconds": null, "sessions": 0 },
    });
    assert_eq!(told, wanted);

    // A box that is not listed, and one that is with the wrong token.
    assert_eq!(ask(&edge, "attic", OTHER_TOKEN).await, (404, Value::Null));
    assert_eq!(ask(&edge, "den", OTHER_TOKEN).await.0, 401);
    edge.shutdown().await;
}

#[tokio::test]
async fn only_a_listed_box_has_the_workers_tunnel_service() {
    let edge = edge().await;
    let services = || {
        let file = edge.tunnel_json().unwrap_or_default();
        let file: Value = serde_json::from_str(&file).unwrap_or_default();
        file["services"].clone()
    };
    let both = || ["den", "attic"].iter().all(|id| services()[id].is_object());
    assert!(edge.wait_for(both).await, "{}", services());
    let worker = json!({ "token": GOOD_TOKEN, "bind": "127.0.0.1:26990" });
    assert_eq!(services()["den:t3code"], worker);
    assert_eq!(services()["attic:t3code"], Value::Null);
    edge.shutdown().await;
}

#[tokio::test]
async fn an_edge_without_t3_code_tells_nobody_anything() {
    let edge = Edge::start("t3code-off", &tenants()).await;
    assert_eq!(ask(&edge, "den", GOOD_TOKEN).await, (404, Value::Null));
    edge.shutdown().await;
}
