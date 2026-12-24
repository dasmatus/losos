//! A stand-in for the mesh's Docker: it keeps the job services it is given,
//! and a test says what their tasks do.

use std::collections::BTreeMap;
use std::future::{ready, Ready};
use std::path::Path;
use std::sync::Arc;

use axum::extract::{Path as Named, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use tokio::sync::Mutex;

#[derive(Default)]
struct Inner {
    /// Each service's spec and its one task.
    services: BTreeMap<String, (Value, Value)>,
    refuse: bool,
    /// What every job wrote, a line each; `hello` when empty.
    wrote: Vec<String>,
}

/// The daemon's state, shared with the test.
#[derive(Clone, Default)]
pub(super) struct Docker(Arc<Mutex<Inner>>);

impl Docker {
    /// Serve on the socket `path`.
    pub(super) fn serve(&self, path: &Path) {
        let listener = tokio::net::UnixListener::bind(path).expect("bind the socket");
        let app = Router::new()
            .route("/nodes", get(Self::nodes))
            .route("/services", get(Self::list))
            .route("/services/create", post(Self::create))
            .route("/services/{name}", delete(Self::remove))
            .route("/services/{name}/logs", get(Self::logs))
            .route("/tasks", get(Self::tasks))
            .with_state(self.clone());
        tokio::spawn(async move { axum::serve(listener, app).await });
    }

    /// Set the task of every service: Swarm's word, wish and exit code.
    pub(super) async fn all_are(&self, state: &str, exit_code: i64) {
        for (_, task) in self.0.lock().await.services.values_mut() {
            *task = json!({
                "Status": { "State": state, "ContainerStatus": { "ExitCode": exit_code } },
                "DesiredState": "complete"
            });
        }
    }

    pub(super) async fn refuse(&self) {
        self.0.lock().await.refuse = true;
    }

    pub(super) async fn wrote(&self, lines: Vec<String>) {
        self.0.lock().await.wrote = lines;
    }

    /// Add a service no ledger knows.
    pub(super) async fn stray(&self, name: &str) {
        let spec = json!({ "Name": name });
        let entry = (spec, Value::Null);
        let mut inner = self.0.lock().await;
        inner.services.insert(name.to_string(), entry);
    }

    pub(super) async fn specs(&self) -> Vec<Value> {
        let inner = self.0.lock().await;
        inner
            .services
            .values()
            .map(|(spec, _)| spec.clone())
            .collect()
    }

    fn nodes(Query(query): Query<BTreeMap<String, String>>) -> Ready<Json<Value>> {
        let joined = query["filters"].contains("losos.node=seller-box");
        ready(Json(if joined {
            json!([{ "ID": "node-1" }])
        } else {
            json!([])
        }))
    }

    async fn list(State(docker): State<Self>) -> Json<Value> {
        let specs = docker.specs().await;
        let all: Vec<Value> = specs.iter().map(|spec| json!({ "Spec": spec })).collect();
        Json(json!(all))
    }

    async fn create(
        State(docker): State<Self>,
        Json(spec): Json<Value>,
    ) -> (StatusCode, Json<Value>) {
        let mut inner = docker.0.lock().await;
        if inner.refuse {
            let said = json!({ "message": "no" });
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(said));
        }
        let name = spec["Name"].as_str().expect("a name").to_string();
        let task = json!({ "Status": { "State": "pending" }, "DesiredState": "complete" });
        inner.services.insert(name, (spec, task));
        (StatusCode::CREATED, Json(json!({ "ID": "service-1" })))
    }

    async fn remove(State(docker): State<Self>, Named(name): Named<String>) -> StatusCode {
        let mut inner = docker.0.lock().await;
        if inner.services.remove(&name).is_some() {
            StatusCode::OK
        } else {
            StatusCode::NOT_FOUND
        }
    }

    async fn logs(
        State(docker): State<Self>,
        Named(name): Named<String>,
        Query(query): Query<BTreeMap<String, String>>,
    ) -> (StatusCode, Vec<u8>) {
        let inner = docker.0.lock().await;
        if !inner.services.contains_key(&name) {
            return (StatusCode::NOT_FOUND, Vec::new());
        }
        let hello = ["hello".to_string()];
        let all = if inner.wrote.is_empty() {
            &hello[..]
        } else {
            &inner.wrote
        };
        let tail: usize = query["tail"].parse().expect("a count");
        let mut raw = Vec::new();
        for line in &all[all.len().saturating_sub(tail)..] {
            let length = u32::try_from(line.len() + 1).expect("a short line");
            raw.extend([1, 0, 0, 0]);
            raw.extend(length.to_be_bytes());
            raw.extend(format!("{line}\n").bytes());
        }
        (StatusCode::OK, raw)
    }

    async fn tasks(
        State(docker): State<Self>,
        Query(query): Query<BTreeMap<String, String>>,
    ) -> Json<Value> {
        let inner = docker.0.lock().await;
        let asked = |name: &str| query["filters"].contains(name);
        let tasks: Vec<Value> = inner
            .services
            .iter()
            .filter(|(name, _)| asked(name))
            .map(|(_, (_, task))| task.clone())
            .collect();
        Json(json!(tasks))
    }
}
