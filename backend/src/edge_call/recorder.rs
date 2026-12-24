//! The edge's schema with a route behind it that only keeps what reaches it.

use std::path::Path;
use std::sync::{Arc, Mutex};

use losos_edge_graph::{EdgeGraph, Who};
use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload};
use serde_json::{json, Value};

use super::{EdgeCall, Schemes};

#[derive(Clone, Default)]
pub(crate) struct Recorder {
    calls: Arc<Mutex<Vec<Call>>>,
}

impl Carrier for Recorder {
    fn carry(&self, call: Call) -> Carried {
        self.calls.lock().unwrap().push(call);
        let body = json!({ "error": "kept" });
        Box::pin(async move { Answer { status: 409, body } })
    }
}

impl Recorder {
    /// Whether `METHOD /path` stays off GraphQL.
    pub(crate) fn kept(method: &str, path: &str) -> bool {
        let list: Value = serde_json::from_str(EdgeGraph::kept()).unwrap();
        list["kept"].get(format!("{method} {path}")).is_some()
    }

    /// Runs the box's own request for this call through the schema, which
    /// must hand the route every key of `body` as it was, and no other.
    pub(crate) async fn takes(method: &str, path: &str, body: Option<Value>) {
        let edge = EdgeCall {
            curl: Path::new("curl"),
            url: "https://register.example",
            who: Who {
                appliance_id: "mattbox",
                token: "secret-token",
            },
            schemes: Schemes::Https,
            pin: None,
            timeout_secs: 1,
            max_reply: 1,
        };
        let ask = edge
            .ask(method, path, body.as_ref())
            .unwrap_or_else(|| panic!("{method} {path} is not in the schema"));
        let recorder = Recorder::default();
        let asked = Asked::from_post(Some("application/json"), ask.body.as_bytes()).unwrap();
        let schema = EdgeGraph::new().unwrap();
        let said = schema.schema().run(asked, Box::new(recorder.clone())).await;
        let calls = recorder.calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "{method} {path} was refused: {said:?}");
        assert_eq!((&*calls[0].method, &*calls[0].target), (method, path));

        let mut expected = body.unwrap_or_else(|| json!({}));
        let fields = expected.as_object_mut().unwrap();
        fields.remove("appliance_id");
        fields.remove("token");
        let reached = match &calls[0].payload {
            Payload::Json(reached) => reached.clone(),
            Payload::None => json!({}),
            Payload::Text(text) => panic!("{path} takes text: {text}"),
        };
        assert_eq!(reached, expected, "{method} {path}");
    }
}
