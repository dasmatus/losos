//! The boxes in the stub's Swarm.

use std::future::{ready, Ready};

use axum::extract::{Path as UrlPath, State};
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use super::{EngineStub, Kept};

impl EngineStub {
    /// The Swarm's id for the seller's box.
    #[must_use]
    pub fn sellers_node() -> &'static str {
        "sellersnode"
    }

    pub(super) fn node(id: &str) -> Value {
        json!({
            "ID": id,
            "Version": { "Index": 3 },
            "Spec": { "Role": "worker", "Availability": "active", "Labels": {} },
            "Status": { "State": "ready" },
            "Description": { "Engine": { "Labels": { "losos.node": "seller-box" } } },
        })
    }

    /// Whether the seller's box is up from now on.
    ///
    /// # Panics
    /// A call to the stub panicked.
    pub fn set_seller(&self, up: bool) {
        let state = if up { "ready" } else { "down" };
        for node in &mut self.state().nodes {
            if node["ID"] == Self::sellers_node() {
                node["Status"]["State"] = json!(state);
            }
        }
    }

    pub(super) fn nodes(State(kept): State<Kept>) -> Ready<Json<Vec<Value>>> {
        ready(Json(kept.lock().expect("state").nodes.clone()))
    }

    pub(super) fn update_node(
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
}
