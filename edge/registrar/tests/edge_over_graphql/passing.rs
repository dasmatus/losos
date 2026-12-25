//! A front before a real registrar that passes everything on, and keeps
//! what each POST sent and what came back.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, Method, StatusCode, Uri};
use axum::Router;
use serde_json::Value;

use crate::common::Edge;

/// One POST and its answer.
#[derive(Clone, Debug)]
struct Passed {
    path: String,
    sent: Value,
    said: Value,
}

#[derive(Clone, losos_fields::Fields)]
#[fields(get(base))]
pub(crate) struct Passing {
    base: String,
    behind: String,
    client: reqwest::Client,
    passed: Arc<Mutex<Vec<Passed>>>,
}

impl Passing {
    pub(crate) async fn before(edge: &Edge) -> Passing {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let front = Passing {
            base: format!("http://{}", listener.local_addr().unwrap()),
            behind: edge.base().clone(),
            client: edge.client().clone(),
            passed: Arc::default(),
        };
        let routes = Router::new()
            .fallback(Passing::pass)
            .with_state(front.clone());
        tokio::spawn(async move { axum::serve(listener, routes).await });
        front
    }

    async fn pass(
        State(front): State<Passing>,
        method: Method,
        uri: Uri,
        body: Bytes,
    ) -> (StatusCode, String) {
        let sent = serde_json::from_slice(&body).unwrap_or(Value::Null);
        let post = method == Method::POST;
        let request = front
            .client
            .request(method, format!("{}{uri}", front.behind))
            .header(header::CONTENT_TYPE, "application/json")
            .body(body);
        let answer = request.send().await.unwrap();
        let status = answer.status();
        let text = answer.text().await.unwrap();
        if post {
            front.passed.lock().unwrap().push(Passed {
                path: uri.path().to_string(),
                sent,
                said: serde_json::from_str(&text).unwrap_or(Value::Null),
            });
        }
        (status, text)
    }

    /// The last input sent to the schema's field `name`, or null.
    pub(crate) fn input(&self, name: &str) -> Value {
        let call = format!("{{ {name}(input");
        let passed = self.passed.lock().unwrap();
        let asked = |one: &&Passed| {
            let query = one.sent["query"].as_str();
            query.is_some_and(|query| query.contains(&call))
        };
        let last = passed.iter().rfind(asked);
        last.map_or(Value::Null, |one| one.sent["variables"]["input"].clone())
    }

    /// Every POST went to `/graphql`, and the registrar refused none.
    pub(crate) fn only_graphql(&self) {
        let passed = self.passed.lock().unwrap();
        assert_ne!(passed.len(), 0);
        for one in passed.iter() {
            assert_eq!(one.path, "/graphql", "{one:?}");
            assert!(one.said["data"].is_object(), "{one:?}");
            assert!(one.said["errors"][0].is_null(), "{one:?}");
        }
    }

    /// The keys of `value` that carry something.
    pub(crate) fn keys(value: &Value) -> BTreeSet<String> {
        let fields = value.as_object().into_iter().flatten();
        fields
            .filter(|(_, held)| !held.is_null())
            .map(|(name, _)| name.clone())
            .collect()
    }
}
