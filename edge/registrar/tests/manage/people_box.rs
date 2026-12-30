//! A box that takes people as lososd does: it keeps the set it was sent, and
//! one person who only this box has.

use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

#[derive(Default)]
struct Kept {
    digest: Value,
    set: Value,
    /// A password `eva` set at this box: its hash, and when.
    own: Option<(String, u64)>,
    by: String,
}

#[derive(Clone, Default)]
pub(super) struct PeopleBox(Arc<Mutex<Kept>>);

impl PeopleBox {
    pub(super) fn serve(listener: tokio::net::TcpListener) -> PeopleBox {
        let here = PeopleBox::default();
        let read = |State(here): State<PeopleBox>| async move { here.read() };
        let take = |State(here): State<PeopleBox>, headers: HeaderMap, Json(sent): Json<Value>| async move {
            here.take(&headers, &sent)
        };
        let hash = |State(here): State<PeopleBox>, Path(name): Path<String>| async move {
            here.password(&name)
        };
        let app = Router::new()
            .route("/api/people/managed", get(read).post(take))
            .route("/api/people/managed/{name}", get(hash))
            .with_state(here.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        here
    }

    /// The set it was last sent.
    pub(super) fn set(&self) -> Value {
        self.0.lock().unwrap().set.clone()
    }

    /// Who the gateway said made the last change.
    pub(super) fn by(&self) -> String {
        self.0.lock().unwrap().by.clone()
    }

    pub(super) fn eva_sets(&self, hash: &str, at: u64) {
        self.0.lock().unwrap().own = Some((hash.to_string(), at));
    }

    fn read(&self) -> Json<Value> {
        let kept = self.0.lock().unwrap();
        let own = kept.own.as_ref().map_or(0, |(_, at)| *at);
        let mut people = vec![
            json!({ "name": "matus", "displayName": "Matus", "shared": false,
                "groups": ["losos-admins", "losos-owner"], "passwordAt": 5 }),
            json!({ "name": "mina", "displayName": "Mina", "shared": false,
                "groups": ["losos-apps", "losos-locked"], "passwordAt": 7 }),
        ];
        for (name, person) in kept.set["people"].as_object().into_iter().flatten() {
            people.push(json!({ "name": name, "shared": true, "groups": person["groups"],
                "displayName": name, "passwordAt": own.max(person["passwordAt"].as_u64().unwrap()) }));
        }
        Json(
            json!({ "standalone": true, "digest": kept.digest, "people": people,
            "sections": ["apps", "storage"] }),
        )
    }

    fn take(&self, headers: &HeaderMap, sent: &Value) -> Json<Value> {
        let mut kept = self.0.lock().unwrap();
        kept.digest = sent["digest"].clone();
        kept.set = sent["set"].clone();
        kept.by = headers["x-losos-edge-by"].to_str().unwrap().to_string();
        Json(json!({ "digest": kept.digest }))
    }

    fn password(&self, name: &str) -> Json<Value> {
        let kept = self.0.lock().unwrap();
        let own = kept.own.clone().filter(|_| name == "eva");
        let (hash, at) = own.unwrap_or_else(|| (format!("hash of {name}"), 7));
        Json(json!({ "password": hash, "passwordAt": at }))
    }
}
