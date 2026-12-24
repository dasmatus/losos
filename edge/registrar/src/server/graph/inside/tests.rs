//! What a caller is told about a write: 400 only while nothing was done.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use losos_edge_graph::{EdgeGraph, Reply, Signed, Who};
use losos_graph::Asked;
use serde_json::{json, Value};

use super::{Inside, Sign};

/// The bodies the routes were called with.
#[derive(Clone, Default)]
struct Heard(Arc<Mutex<Vec<Value>>>);

impl Heard {
    fn note(&self, body: Value) {
        self.0.lock().expect("not poisoned").push(body);
    }

    fn all(&self) -> Vec<Value> {
        self.0.lock().expect("not poisoned").clone()
    }

    /// Sends `body` as the edge's endpoint would, over the two routes here.
    async fn send(&self, graph: &EdgeGraph, body: &str) -> (StatusCode, String) {
        let routes = Router::new()
            .route("/market/orders", post(order))
            .route("/market/vm-images/ticket", post(ticket))
            .with_state(self.clone());
        let signed = Signed::of(body.as_bytes()).expect("a signed request");
        let asked = Asked::from_post(Some("application/json"), body.as_bytes());
        let inside = Inside::new(routes, Sign::Box(signed));
        let asked = asked.expect("a request");
        let (status, _, said) = inside.run(graph.schema(), asked).await;
        (status, said)
    }
}

/// Takes the order, and answers what is no `Checkout`.
async fn order(State(heard): State<Heard>, Json(body): Json<Value>) -> Json<Value> {
    heard.note(body);
    Json(json!({}))
}

async fn ticket(State(heard): State<Heard>, Json(body): Json<Value>) -> Json<Value> {
    heard.note(body);
    Json(json!({ "upload_id": "up", "upload_path": "/up", "max_bytes": 1 }))
}

fn who() -> Who<'static> {
    Who {
        appliance_id: "alpha",
        token: "secret",
    }
}

#[tokio::test]
async fn a_write_whose_answer_does_not_fit_is_not_a_400() {
    let graph = EdgeGraph::new().expect("the schema");
    let heard = Heard::default();
    let input = json!({ "listing_id": "one", "quantity": 1 });
    let ask = graph.ask("POST", "/market/orders", &input, who());
    let ask = ask.expect("a field");
    let (status, said) = heard.send(&graph, &ask.body).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    assert_eq!(heard.all().len(), 1, "{said}");
    // `NoGraph` would have the box send the order a second time.
    match ask.read(status.as_u16(), &said) {
        Reply::Answer { status, .. } => assert_eq!(status, 502, "{said}"),
        Reply::NoGraph => panic!("the order was placed: {said}"),
    }
}

#[tokio::test]
async fn a_request_the_schema_refuses_is_a_400_and_calls_nothing() {
    let graph = EdgeGraph::new().expect("the schema");
    let heard = Heard::default();
    let order = r#"marketOrder(input: { listing_id: "one", quantity: 1 }) { order_id }"#;
    let refused = [
        "{ noSuchField }".to_string(),
        format!("mutation {{ {order} noSuchField }}"),
        "mutation { marketOrder(input: { quantity: 1 }) { order_id } }".to_string(),
    ];
    for query in refused {
        let body = json!({ "query": query, "extensions": who() }).to_string();
        let (status, said) = heard.send(&graph, &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{query}: {said}");
        assert_eq!(heard.all().len(), 0, "{query}: {said}");
    }
}

#[tokio::test]
async fn a_null_in_the_input_reaches_the_route_as_a_null() {
    // `/market/rpc` answers `id: null` with null and a missing one with 1.
    let graph = EdgeGraph::new().expect("the schema");
    let heard = Heard::default();
    let input = json!({ "name": "disk", "efi": null });
    let ask = graph.ask("POST", "/market/vm-images/ticket", &input, who());
    let (status, said) = heard.send(&graph, &ask.expect("a field").body).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let sent = json!({ "name": "disk", "efi": null, "appliance_id": "alpha", "token": "secret" });
    assert_eq!(heard.all(), [sent], "{said}");
}
