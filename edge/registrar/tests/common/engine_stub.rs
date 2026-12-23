//! A Docker engine on a Unix socket that remembers its services, so a test
//! can look at what the registrar asked the mesh for.

use std::future::{ready, Ready};
use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::extract::{Path as UrlPath, Request, State};
use axum::http::StatusCode;
use axum::middleware::{from_fn_with_state, Next};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

type Kept = Arc<Mutex<EngineState>>;

/// What the stub holds: the calls, the services' specs and the secrets.
#[derive(Default)]
pub struct EngineState {
    pub calls: Vec<String>,
    pub services: Vec<Value>,
    pub secrets: Vec<Value>,
    pub nodes: Vec<Value>,
    /// A guest told to stop is still running.
    pub lingers: bool,
}

/// The stub, served until the test ends.
pub struct EngineStub {
    state: Kept,
}

impl EngineStub {
    /// Listen on `socket`, holding `services` already.
    ///
    /// # Panics
    /// The socket cannot be bound.
    pub fn at(socket: &Path, services: Vec<Value>) -> Self {
        let kept = Kept::default();
        {
            let mut state = kept.lock().expect("state");
            state.services = services;
            // The seller's box, and one that took its name.
            state.nodes = vec![Self::node(Self::sellers_node()), Self::node("forged")];
        }
        let listener = tokio::net::UnixListener::bind(socket).expect("bind the engine stub");
        let app = Router::new()
            .route("/services", get(Self::list))
            .route("/services/create", post(Self::create))
            .route("/services/{name}", get(Self::one))
            .route("/services/{name}/update", post(Self::update))
            .route("/secrets/create", post(Self::secret))
            .route("/nodes", get(Self::nodes))
            .route("/nodes/{id}/update", post(Self::update_node))
            .route("/tasks", get(Self::tasks))
            .layer(from_fn_with_state(kept.clone(), Self::note))
            .with_state(kept.clone());
        tokio::spawn(async move { axum::serve(listener, app).await });
        Self { state: kept }
    }

    /// Look at what it holds now.
    ///
    /// # Panics
    /// A call to the stub panicked.
    pub fn state(&self) -> std::sync::MutexGuard<'_, EngineState> {
        self.state.lock().expect("state")
    }

    /// How many calls made or changed a service.
    #[must_use]
    pub fn writes(&self) -> usize {
        let state = self.state();
        let made = state
            .calls
            .iter()
            .filter(|call| call.starts_with("POST /services"));
        made.count()
    }

    /// Write down each call before it is answered.
    async fn note(State(kept): State<Kept>, request: Request, next: Next) -> Response {
        let call = format!("{} {}", request.method(), request.uri().path());
        kept.lock().expect("state").calls.push(call);
        next.run(request).await
    }

    /// The Swarm's id for the seller's box.
    #[must_use]
    pub fn sellers_node() -> &'static str {
        "sellersnode"
    }

    fn node(id: &str) -> Value {
        json!({
            "ID": id,
            "Version": { "Index": 3 },
            "Spec": { "Role": "worker", "Availability": "active", "Labels": {} },
            "Description": { "Engine": { "Labels": { "losos.node": "seller-box" } } },
        })
    }

    fn nodes(State(kept): State<Kept>) -> Ready<Json<Vec<Value>>> {
        ready(Json(kept.lock().expect("state").nodes.clone()))
    }

    fn update_node(
        State(kept): State<Kept>,
        UrlPath(id): UrlPath<String>,
        Json(changed): Json<Value>,
    ) -> Ready<StatusCode> {
        let mut state = kept.lock().expect("state");
        for node in state.nodes.iter_mut().filter(|node| node["ID"] == *id) {
            node["Spec"] = changed.clone();
        }
        ready(StatusCode::OK)
    }

    /// A service as Docker lists it.
    fn shown(spec: &Value) -> Value {
        json!({ "ID": Self::id(spec), "Version": { "Index": 7 }, "Spec": spec })
    }

    fn id(spec: &Value) -> String {
        format!("id-{}", spec["Name"].as_str().unwrap_or_default())
    }

    fn list(State(kept): State<Kept>) -> Ready<Json<Vec<Value>>> {
        let state = kept.lock().expect("state");
        ready(Json(state.services.iter().map(Self::shown).collect()))
    }

    fn create(
        State(kept): State<Kept>,
        Json(spec): Json<Value>,
    ) -> Ready<(StatusCode, Json<Value>)> {
        let id = Self::id(&spec);
        kept.lock().expect("state").services.push(spec);
        ready((StatusCode::CREATED, Json(json!({ "ID": id }))))
    }

    fn one(
        State(kept): State<Kept>,
        UrlPath(name): UrlPath<String>,
    ) -> Ready<Result<Json<Value>, StatusCode>> {
        let state = kept.lock().expect("state");
        let mut all = state.services.iter();
        let found = all.find(|spec| spec["Name"] == *name);
        let shown = found.map(|spec| Json(Self::shown(spec)));
        ready(shown.ok_or(StatusCode::NOT_FOUND))
    }

    fn update(
        State(kept): State<Kept>,
        UrlPath(name): UrlPath<String>,
        Json(changed): Json<Value>,
    ) -> Ready<Json<Value>> {
        let mut state = kept.lock().expect("state");
        for spec in &mut state.services {
            if spec["Name"] == *name {
                *spec = changed.clone();
            }
        }
        ready(Json(json!({})))
    }

    fn secret(State(kept): State<Kept>, Json(spec): Json<Value>) -> Ready<Json<Value>> {
        let id = Self::id(&spec);
        kept.lock().expect("state").secrets.push(spec);
        ready(Json(json!({ "ID": id })))
    }

    /// Every service that should run has one running task; one labelled
    /// `stuck` never gets past starting.
    fn tasks(State(kept): State<Kept>) -> Ready<Json<Vec<Value>>> {
        let state = kept.lock().expect("state");
        let wanted =
            |spec: &&Value| state.lingers || spec["Mode"]["Replicated"]["Replicas"] != json!(0);
        let tasks = state.services.iter().filter(wanted).map(|spec| {
            let stuck = spec["Labels"]["stuck"] == true;
            json!({
                "ID": "t",
                "ServiceID": Self::id(spec),
                "DesiredState": "running",
                "Status": { "State": if stuck { "starting" } else { "running" } },
            })
        });
        ready(Json(tasks.collect()))
    }
}
