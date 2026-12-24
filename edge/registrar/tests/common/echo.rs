//! Holds the edge's GraphQL schema to what the routes really answer. Every
//! answer a test gets from a route is put through the schema and back, as an
//! edge serves it and a box reads it, and has to come out as it went in.

use std::sync::{Arc, Mutex};

use losos_edge_graph::{EdgeGraph, Reply, Who};
use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload};
use serde_json::{json, Value};

/// A carrier that gives every field one recorded answer.
#[derive(Clone)]
pub struct Echo {
    answer: Answer,
    heard: Arc<Mutex<Option<Call>>>,
}

impl Carrier for Echo {
    fn carry(&self, call: Call) -> Carried {
        *self.heard.lock().expect("not poisoned") = Some(call);
        let answer = self.answer.clone();
        Box::pin(async move { answer })
    }
}

impl Echo {
    /// Check that `method path` with `sent`, answered with this status and
    /// text, is the same answer over GraphQL. A route that stays REST passes.
    ///
    /// # Panics
    /// When it is not.
    pub async fn hold(method: &str, path: &str, sent: &Value, (status, text): (u16, &str)) {
        let graph = EdgeGraph::new().expect("the schema");
        let who = Who {
            appliance_id: "echo",
            token: "echo",
        };
        let Some(ask) = graph.ask(method, path, sent, who) else {
            return;
        };
        let echo = Echo {
            answer: Self::carried(status, text),
            heard: Arc::default(),
        };
        let asked =
            Asked::from_post(Some("application/json"), ask.body.as_bytes()).expect("a request");
        let said = graph.schema().run(asked, Box::new(echo.clone())).await;
        let heard = echo.heard.lock().expect("not poisoned").take();
        let code = if heard.is_some() { 200 } else { 400 };
        let said = json!(said).to_string();
        match ask.read(code, &said) {
            // A body the schema does not take is one the route refused too.
            Reply::NoGraph => assert!(
                status >= 400,
                "{path} took what the schema refuses: {sent}: {said}"
            ),
            Reply::Answer { status: got, body } => {
                assert_eq!(
                    (got, Self::value(&body)),
                    Self::expected(status, text),
                    "{path} differs over GraphQL"
                );
                let call = heard.expect("the route was called");
                if let Payload::Json(received) = call.payload {
                    assert_eq!(received, Self::unsigned(sent), "{path}");
                }
            }
        }
    }

    /// What a route's answer is over GraphQL: a success is 200, or 204 when
    /// it is empty. A refusal keeps its status and words; one that is JSON
    /// with nothing beside its `error` comes as the words alone.
    #[must_use]
    pub fn expected(status: u16, text: &str) -> (u16, Value) {
        let class = match status {
            200..300 if text.is_empty() => 204,
            200..300 => 200,
            refusal => refusal,
        };
        let mut value = Self::value(text);
        if class >= 400 && value.as_object().is_some_and(|said| said.len() == 1) {
            if let Some(words) = value.get_mut("error").map(Value::take) {
                value = words;
            }
        }
        (class, value)
    }

    /// JSON where it is JSON, and otherwise the words.
    #[must_use]
    pub fn value(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or_else(|_| json!(text))
    }

    /// The answer as the edge carries it out of the route.
    fn carried(status: u16, text: &str) -> Answer {
        let body = match (status, Self::value(text)) {
            (200..300, _) if text.is_empty() => json!(true),
            (200..300, value) | (_, value @ Value::Object(_)) => value,
            _ => json!({ "error": text }),
        };
        Answer { status, body }
    }

    fn unsigned(sent: &Value) -> Value {
        let mut input = sent.as_object().cloned().unwrap_or_default();
        input.retain(|name, _| name != "appliance_id" && name != "token");
        Value::Object(input)
    }
}
