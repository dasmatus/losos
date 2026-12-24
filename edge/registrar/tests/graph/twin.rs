//! One box asking the same thing twice: on the route itself, and as a
//! GraphQL request to the same edge.

use losos_edge_graph::{EdgeGraph, Reply, Who};
use serde_json::{json, Value};

use crate::common::echo::Echo;
use crate::common::escrow::{auth, with};
use crate::common::Edge;

pub(crate) struct Twin<'a> {
    edge: &'a Edge,
    id: &'a str,
    token: &'a str,
    graph: EdgeGraph,
}

impl<'a> Twin<'a> {
    pub(crate) fn new(edge: &'a Edge, id: &'a str, token: &'a str) -> Self {
        let graph = EdgeGraph::new().expect("the schema");
        Self {
            edge,
            id,
            token,
            graph,
        }
    }

    /// The route's own answer, its status as GraphQL gives it.
    pub(crate) async fn rest(&self, path: &str, input: &Value) -> (u16, Value) {
        let sent = with(auth(self.id, self.token), input.clone());
        let (status, text) = self.edge.post(path, sent).await;
        Echo::expected(status, &text)
    }

    /// The same call as a field of `POST /graphql`.
    pub(crate) async fn graph(&self, path: &str, input: &Value) -> (u16, Value) {
        self.field("POST", path, input).await
    }

    async fn field(&self, method: &str, path: &str, input: &Value) -> (u16, Value) {
        let who = Who {
            appliance_id: self.id,
            token: self.token,
        };
        let ask = self.graph.ask(method, path, input, who);
        let ask = ask.unwrap_or_else(|| panic!("{path} is no field"));
        let (status, text) = send(self.edge, &ask.body).await;
        match ask.read(status, &text) {
            Reply::Answer { status, body } => (status, Echo::value(&body)),
            Reply::NoGraph => panic!("{path} never ran: {status} {text}"),
        }
    }

    /// Both ways, for a call that may be made twice. The answers are the
    /// same; the one answer comes back.
    pub(crate) async fn same(&self, path: &str, input: Value) -> (u16, Value) {
        self.same_but(path, input, &[]).await
    }

    /// As [`Twin::same`], where the values under `fresh` are made anew by
    /// every call: only their kinds are compared.
    pub(crate) async fn same_but(&self, path: &str, input: Value, fresh: &[&str]) -> (u16, Value) {
        let mut rest = self.rest(path, &input).await;
        let mut graph = self.graph(path, &input).await;
        let answer = graph.clone();
        blur(&mut rest.1, fresh);
        blur(&mut graph.1, fresh);
        assert_eq!(rest, graph, "{path} with {input}");
        answer
    }

    /// Both ways, for a route anyone may read.
    pub(crate) async fn same_get(&self, path: &str) -> (u16, Value) {
        let url = format!("{}{path}", self.edge.base);
        let reply = self.edge.client.get(url).send().await.expect("an answer");
        let status = reply.status().as_u16();
        let text = reply.text().await.expect("a body");
        let graph = self.field("GET", path, &json!({})).await;
        assert_eq!(Echo::expected(status, &text), graph, "{path}");
        graph
    }
}

/// `POST /graphql` with `body` as JSON: the status and the text.
pub(crate) async fn send(edge: &Edge, body: &str) -> (u16, String) {
    let reply = edge
        .client
        .post(format!("{}{}", edge.base, EdgeGraph::path()))
        .header("content-type", "application/json")
        .body(body.to_string())
        .send()
        .await
        .expect("an answer");
    let status = reply.status().as_u16();
    (status, reply.text().await.expect("a body"))
}

/// Puts the kind of value in place of every value under one of `names`.
fn blur(value: &mut Value, names: &[&str]) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(|item| blur(item, names)),
        Value::Object(fields) => {
            for (name, inner) in fields {
                if !names.contains(&name.as_str()) {
                    blur(inner, names);
                } else if inner.is_string() {
                    *inner = json!("some text");
                } else if inner.is_number() {
                    *inner = json!(0);
                }
            }
        }
        _ => {}
    }
}
