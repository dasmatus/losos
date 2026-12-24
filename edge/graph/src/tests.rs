use std::sync::{Arc, Mutex};

use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload};
use serde_json::{json, Value};

use crate::{EdgeGraph, Reply, Signed, Who};

/// An edge that gives every route one answer and keeps the calls.
#[derive(Clone)]
struct Edge {
    answer: Answer,
    calls: Arc<Mutex<Vec<Call>>>,
}

impl Carrier for Edge {
    fn carry(&self, call: Call) -> Carried {
        self.calls.lock().unwrap().push(call);
        let answer = self.answer.clone();
        Box::pin(async move { answer })
    }
}

impl Edge {
    fn new(status: u16, body: Value) -> Edge {
        Edge {
            answer: Answer { status, body },
            calls: Arc::default(),
        }
    }

    fn who() -> Who<'static> {
        Who {
            appliance_id: "mattbox",
            token: "secret",
        }
    }

    async fn call(&self, method: &str, path: &str, body: Value) -> Reply {
        let graph = EdgeGraph::new().unwrap();
        let ask = graph.ask(method, path, &body, Edge::who()).unwrap();
        let asked = Asked::from_post(Some("application/json"), ask.body.as_bytes()).unwrap();
        let said = graph.schema().run(asked, Box::new(self.clone())).await;
        let ran = !self.calls.lock().unwrap().is_empty();
        let status = if ran { 200 } else { 400 };
        ask.read(status, &serde_json::to_string(&said).unwrap())
    }

    fn answered(reply: Reply) -> (u16, Value) {
        let Reply::Answer { status, body } = reply else {
            panic!("{reply:?}");
        };
        let value = serde_json::from_str(&body).unwrap_or(Value::String(body));
        (status, value)
    }
}

#[tokio::test]
async fn a_call_reaches_its_route_without_the_credentials() {
    let edge = Edge::new(200, json!({ "tunnel_port": 7001 }));
    let body = json!({ "appliance_id": "x", "token": "y", "hostname": "a.example" });
    let reply = edge.call("POST", "/register", body).await;
    assert_eq!(Edge::answered(reply), (200, json!({ "tunnel_port": 7001 })));
    let calls = edge.calls.lock().unwrap();
    assert_eq!(calls[0].target, "/register");
    let sent = Payload::Json(json!({ "hostname": "a.example" }));
    assert_eq!(calls[0].payload, sent);
}

#[tokio::test]
async fn a_key_the_route_left_out_stays_out_and_a_null_stays() {
    let view = json!({ "rules": { "images": [], "memoryMibPerVcpu": null }, "jobs": [{
        "id": "rent-1", "state": "queued", "outcome": null, "image": "a", "vcpu": 1,
        "memoryMib": 512, "maxSeconds": 60, "command": [], "createdAt": 1, "startedAt": null,
        "endedAt": null, "exitCode": null, "why": null, "order": null, "vcpuHoursDrawn": 0,
        "vcpuHoursCharged": null,
    }]});
    let edge = Edge::new(200, view.clone());
    let reply = edge.call("POST", "/market/compute/jobs", json!({})).await;
    assert_eq!(Edge::answered(reply), (200, view));
}

#[tokio::test]
async fn an_empty_success_is_a_204_and_a_refusal_keeps_its_words() {
    let done = Edge::new(200, json!(true));
    let reply = done.call("POST", "/deregister", json!({})).await;
    assert_eq!(Edge::answered(reply), (204, json!("")));

    let reply = done.call("POST", "/heartbeat", json!({})).await;
    assert_eq!(Edge::answered(reply), (204, json!("")));

    let plain = Edge::new(404, json!({ "error": "unknown appliance; re-register" }));
    let reply = plain.call("POST", "/heartbeat", json!({})).await;
    assert_eq!(
        Edge::answered(reply),
        (404, json!("unknown appliance; re-register"))
    );

    let coded = json!({ "code": "owed", "error": "fees" });
    let reply = Edge::new(409, coded.clone())
        .call("POST", "/market/sales/release", json!({}))
        .await;
    assert_eq!(Edge::answered(reply), (409, coded));
}

#[tokio::test]
async fn only_a_request_that_never_ran_goes_to_the_route() {
    let edge = Edge::new(200, json!({ "tunnel_port": 1 }));
    let unknown = json!({ "hostname": "a", "colour": "red" });
    let reply = edge.call("POST", "/register", unknown).await;
    assert_eq!(reply, Reply::NoGraph);
    assert_eq!(edge.calls.lock().unwrap().len(), 0);

    // It ran, and the answer does not fit the schema.
    let odd = Edge::new(200, json!({}));
    let reply = odd
        .call("POST", "/register", json!({ "hostname": "a" }))
        .await;
    assert_eq!(Edge::answered(reply).0, 502);

    let graph = EdgeGraph::new().unwrap();
    let ask = graph
        .ask("POST", "/deregister", &json!({}), Edge::who())
        .unwrap();
    for (status, body) in [(404, ""), (405, ""), (400, "{}")] {
        assert_eq!(ask.read(status, body), Reply::NoGraph);
    }
    for status in [401, 429, 503, 504] {
        assert_eq!(
            Edge::answered(ask.read(status, "no")),
            (status, json!("no"))
        );
    }
    for (status, body) in [(200, "<html>"), (201, "{}"), (204, ""), (302, "")] {
        assert_eq!(Edge::answered(ask.read(status, body)).0, 502);
    }
}

#[test]
fn the_credentials_are_beside_the_query_and_not_in_it() {
    let graph = EdgeGraph::new().unwrap();
    let ask = graph
        .ask("POST", "/market/account", &json!({}), Edge::who())
        .unwrap();
    let sent: Value = serde_json::from_str(&ask.body).unwrap();
    assert!(!sent["query"].as_str().unwrap().contains("secret"));
    let signed = Signed::of(ask.body.as_bytes()).unwrap();
    assert_eq!(
        (&*signed.appliance_id, &*signed.token),
        ("mattbox", "secret")
    );
    assert!(Signed::of(b"{\"query\":\"{ a }\"}").is_none());
}

#[test]
fn a_route_that_stays_has_no_request() {
    let graph = EdgeGraph::new().unwrap();
    let ask = graph.ask("POST", "/ci/claim", &json!({}), Edge::who());
    assert!(ask.is_none());
}
