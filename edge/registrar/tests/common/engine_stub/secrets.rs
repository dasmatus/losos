//! The secrets the stub keeps for its services.

use std::future::{ready, Ready};

use axum::extract::{Path as UrlPath, State};
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use super::{EngineStub, Kept};

impl EngineStub {
    pub(super) fn secret(State(kept): State<Kept>, Json(spec): Json<Value>) -> Ready<Json<Value>> {
        let id = Self::id(&spec);
        kept.lock().expect("state").secrets.push(spec);
        ready(Json(json!({ "ID": id })))
    }

    pub(super) fn one_secret(
        State(kept): State<Kept>,
        UrlPath(name): UrlPath<String>,
    ) -> Ready<Result<Json<Value>, StatusCode>> {
        let state = kept.lock().expect("state");
        let found = state.secrets.iter().find(|spec| spec["Name"] == *name);
        ready(
            found
                .map(|spec| Json(Self::shown(spec)))
                .ok_or(StatusCode::NOT_FOUND),
        )
    }

    pub(super) fn drop_secret(
        State(kept): State<Kept>,
        UrlPath(name): UrlPath<String>,
    ) -> Ready<StatusCode> {
        ready(Self::take(&mut kept.lock().expect("state").secrets, &name))
    }
}
