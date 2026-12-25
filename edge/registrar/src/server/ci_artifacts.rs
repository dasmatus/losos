//! Mesh CI's artifact routes (`crate::ci::artifacts`): the box that runs a
//! job puts its build outputs here, the box that sent it takes them. Same
//! envelope and `cluster` bit as the queue's routes (`super::ci`).

use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use base64::Engine as _;
use serde::Deserialize;

use super::ci::{busy, member, Auth};
use super::AppState;
use crate::ci::artifacts::ArtifactLimit;
use crate::ci::CiError;

#[derive(Debug, Deserialize)]
struct PutReq {
    #[serde(flatten)]
    auth: Auth,
    id: String,
    name: String,
    /// The gzipped tar, base64.
    data: String,
}

#[derive(Debug, Deserialize)]
struct TakeReq {
    #[serde(flatten)]
    auth: Auth,
    id: String,
    /// Empty: list the names instead.
    #[serde(default)]
    name: String,
}

/// Mesh CI's artifact routes on the edge.
pub(super) struct ArtifactRoutes;

impl ArtifactRoutes {
    /// Puts the runner's artifact for a job it runs.
    async fn put(State(st): State<AppState>, Json(req): Json<PutReq>) -> Response {
        let ci = match member(&st, &req.auth).await {
            Ok(ci) => ci,
            Err(r) => return *r,
        };
        let Ok(_permit) = ci.inflight().try_acquire() else {
            return busy();
        };
        let Ok(data) = base64::engine::general_purpose::STANDARD.decode(req.data.as_bytes()) else {
            return CiError::Invalid("the artifact is base64").into_response();
        };
        match ci
            .put_artifact(req.auth.appliance_id(), &req.id, &req.name, &data)
            .await
        {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(e) => e.into_response(),
        }
    }

    /// The names of a finished job's artifacts, or one of them, which then
    /// leaves the edge.
    async fn take(State(st): State<AppState>, Json(req): Json<TakeReq>) -> Response {
        let ci = match member(&st, &req.auth).await {
            Ok(ci) => ci,
            Err(r) => return *r,
        };
        let Ok(_permit) = ci.inflight().try_acquire() else {
            return busy();
        };
        let (origin, id) = (req.auth.appliance_id(), &req.id);
        if req.name.is_empty() {
            return match ci.artifact_names(origin, id).await {
                Ok(names) => Json(serde_json::json!({ "names": names })).into_response(),
                Err(e) => e.into_response(),
            };
        }
        match ci.take_artifact(origin, id, &req.name).await {
            Ok(data) => {
                let data = base64::engine::general_purpose::STANDARD.encode(data);
                Json(serde_json::json!({ "data": data })).into_response()
            }
            Err(e) => e.into_response(),
        }
    }

    /// The routes, outside the guard like the queue's.
    pub(super) fn router(state: AppState) -> Router {
        let body = ArtifactLimit::Bytes.get() / 3 * 4 + 64 * 1024;
        Router::new()
            .route(
                "/ci/artifact/put",
                post(ArtifactRoutes::put).layer(DefaultBodyLimit::max(body)),
            )
            .route("/ci/artifact/take", post(ArtifactRoutes::take))
            .with_state(state)
    }
}
