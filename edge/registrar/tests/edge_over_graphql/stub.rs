//! An edge made of its answers: the old routes, and a GraphQL endpoint that
//! is missing, broken, or the real schema over the same answers.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{StatusCode, Uri};
use axum::Router;
use losos_edge_graph::{EdgeGraph, Signed};
use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload};
use serde_json::{json, Value};

/// What `/graphql` is on this edge.
#[derive(Clone)]
pub(crate) enum Graph {
    Missing,
    Fails(StatusCode),
    Hangs,
    Serves(Box<EdgeGraph>),
}

/// What a route answers to a body.
pub(crate) type Says = fn(&str, &Value) -> (u16, Value);

#[derive(Clone, losos_fields::Fields)]
#[fields(get(base))]
pub(crate) struct Stub {
    base: String,
    graph: Graph,
    says: Says,
    seen: Arc<Mutex<Seen>>,
}

/// The calls so far.
#[derive(Default, Clone, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Seen {
    /// How often `/graphql` was asked.
    graph: usize,
    /// The calls of the old routes, and of the routes behind GraphQL.
    old: Vec<(String, Value)>,
    fields: Vec<(String, Value)>,
    /// Who signed the last GraphQL request.
    who: (String, String),
}

impl Stub {
    pub(crate) async fn start(graph: Graph, says: Says) -> Stub {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let stub = Stub {
            base: format!("http://{}", listener.local_addr().unwrap()),
            graph,
            says,
            seen: Arc::default(),
        };
        let routes = Router::new()
            .fallback(Stub::answer)
            .with_state(stub.clone());
        tokio::spawn(async move { axum::serve(listener, routes).await });
        stub
    }

    /// The real schema.
    pub(crate) fn serves() -> Graph {
        Graph::Serves(Box::new(EdgeGraph::new().unwrap()))
    }
    pub(crate) fn seen(&self) -> Seen {
        self.seen.lock().unwrap().clone()
    }

    /// Waits until the calls so far are what `enough` wants.
    pub(crate) async fn until(&self, enough: impl Fn(&Seen) -> bool) -> Seen {
        for _ in 0..500 {
            let seen = self.seen();
            if enough(&seen) {
                return seen;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let seen = self.seen();
        panic!("graph {}, old {:?}", seen.graph, seen.old);
    }

    async fn answer(State(stub): State<Stub>, uri: Uri, body: Bytes) -> (StatusCode, String) {
        if uri.path() == EdgeGraph::path() {
            stub.seen.lock().unwrap().graph += 1;
            return stub.over_graph(&body).await;
        }
        let body = serde_json::from_slice(&body).unwrap_or(Value::Null);
        let (status, answer) = (stub.says)(uri.path(), &body);
        let call = (uri.path().to_string(), body);
        stub.seen.lock().unwrap().old.push(call);
        (StatusCode::from_u16(status).unwrap(), answer.to_string())
    }

    async fn over_graph(&self, body: &[u8]) -> (StatusCode, String) {
        let graph = match &self.graph {
            Graph::Missing => return (StatusCode::NOT_FOUND, String::new()),
            Graph::Fails(status) => return (*status, "down".to_string()),
            Graph::Hangs => {
                tokio::time::sleep(Duration::from_hours(1)).await;
                return (StatusCode::OK, String::new());
            }
            Graph::Serves(graph) => graph,
        };
        let signed = Signed::of(body).unwrap();
        self.seen.lock().unwrap().who = (
            signed.appliance_id().to_string(),
            signed.token().to_string(),
        );
        let before = self.seen().fields.len();
        let asked = Asked::from_post(Some("application/json"), body).unwrap();
        let said = graph.schema().run(asked, Box::new(self.clone())).await;
        let ran = self.seen().fields.len() > before;
        let status = if ran { 200 } else { 400 };
        let status = StatusCode::from_u16(status).unwrap();
        (status, json!(said).to_string())
    }
}

impl Carrier for Stub {
    fn carry(&self, call: Call) -> Carried {
        let Payload::Json(input) = call.payload() else {
            panic!("{call:?}");
        };
        let (status, body) = (self.says)(call.target(), input);
        self.seen
            .lock()
            .unwrap()
            .fields
            .push((call.target().clone(), input.clone()));
        Box::pin(async move { Answer::new(status, body) })
    }
}
