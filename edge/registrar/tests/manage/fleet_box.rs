//! A box that takes settings as lososd does: `POST /api/site` writes them
//! down and starts a rebuild, which here never ends.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

#[derive(Default)]
struct Kept {
    set: BTreeMap<String, Value>,
    posts: Vec<Value>,
    token: String,
}

#[derive(Clone, Default)]
pub(super) struct Standin(Arc<Mutex<Kept>>);

impl Standin {
    pub(super) fn serve(listener: tokio::net::TcpListener) -> Standin {
        let standin = Standin::default();
        let mut kept = standin.0.lock().unwrap();
        kept.set.insert("chat.enable".into(), json!("true"));
        drop(kept);
        let site = |State(standin): State<Standin>| async move { standin.site() };
        let status = |State(standin): State<Standin>| async move { standin.status() };
        let take = |State(standin): State<Standin>,
                    headers: HeaderMap,
                    Json(change): Json<Value>| async move {
            standin.take(&headers, &change)
        };
        let app = Router::new()
            .route("/api/site", get(site).post(take))
            .route("/api/status", get(status))
            .with_state(standin.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        standin
    }

    /// Every change it was sent.
    pub(super) fn posts(&self) -> Vec<Value> {
        self.0.lock().unwrap().posts.clone()
    }

    /// The token the last change came with.
    pub(super) fn token(&self) -> String {
        self.0.lock().unwrap().token.clone()
    }

    fn site(&self) -> Json<Value> {
        let kept = self.0.lock().unwrap();
        let row = |name: &str, own: bool| {
            json!({ "name": name, "group": "general", "editor": { "kind": "bool" },
                "nixType": "boolean", "description": "d", "danger": false, "readOnly": false,
                "managed": true, "perBox": own, "set": kept.set.get(name) })
        };
        let options = [row("chat.enable", false), row("hostName", true)];
        Json(
            json!({ "available": true, "version": 1, "options": options, "stray": [], "excluded": {} }),
        )
    }

    fn take(&self, headers: &HeaderMap, change: &Value) -> (StatusCode, Json<Value>) {
        let mut kept = self.0.lock().unwrap();
        kept.token = headers["x-losos-edge"].to_str().unwrap().to_string();
        kept.posts.push(change.clone());
        if change["set"]["chat.enable"] == "maybe" {
            let why = "losos.chat.enable must be true or false";
            return (StatusCode::BAD_REQUEST, Json(json!({ "error": why })));
        }
        for (name, raw) in change["set"].as_object().unwrap() {
            kept.set.insert(name.clone(), raw.clone());
        }
        (StatusCode::OK, Json(json!({ "job": "1" })))
    }

    fn status(&self) -> Json<Value> {
        let kept = self.0.lock().unwrap();
        let took = kept
            .posts
            .iter()
            .any(|post| post["set"]["chat.enable"] != "maybe");
        Json(json!({ "state": if took { "building" } else { "idle" }, "message": "" }))
    }
}
