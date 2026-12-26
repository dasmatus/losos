//! `POST /t3code/env`: run one environment request on a T3 Code box, pinned
//! or balanced. Merged outside the guard: a request may wait for its box.

use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use losos_t3_core::{EnvAnswer, EnvAsk};
use serde::Deserialize;

use crate::action::Action;
use crate::server::{authenticate, AppState};
use crate::t3code::EnvError;

/// One environment body may carry a full write, escaped in JSON.
#[repr(usize)]
enum BodyLimit {
    Bytes = 1024 * 1024,
}

/// The call's body.
#[derive(Debug, Deserialize)]
struct EnvReq {
    appliance_id: String,
    token: String,
    #[serde(default, rename = "box")]
    target: Option<String>,
    #[serde(default)]
    key: Option<String>,
    ask: EnvAsk,
}

impl EnvReq {
    async fn answer(State(st): State<AppState>, Json(req): Json<Self>) -> Response {
        if let Err(error) = authenticate(&st, &req.appliance_id, &req.token).await {
            return error.into_response();
        }
        let Some(t3code) = &st.t3code else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let key = req.key.as_deref().unwrap_or("");
        match t3code
            .env(&req.appliance_id, req.target.as_deref(), key, req.ask)
            .await
        {
            Ok(reply) => {
                let kind = match reply.answer() {
                    EnvAnswer::Exec { .. } => "exec",
                    EnvAnswer::ReadFile { .. } => "read",
                    EnvAnswer::WriteFile { .. } => "write",
                    EnvAnswer::ListDir { .. } => "list",
                    EnvAnswer::Error { .. } => "error",
                };
                tracing::debug!(
                    target: Action::T3Code.target(),
                    "environment {kind} on {}",
                    reply.host()
                );
                Json(reply).into_response()
            }
            Err(error) => Self::refused(&error),
        }
    }

    fn refused(error: &EnvError) -> Response {
        let status = match error {
            EnvError::NotListed => StatusCode::NOT_FOUND,
            EnvError::UnknownBox(_) | EnvError::BadRequest(_) => StatusCode::BAD_REQUEST,
            EnvError::NoneConnected | EnvError::NoneAnswered => StatusCode::SERVICE_UNAVAILABLE,
            EnvError::TimedOut => StatusCode::GATEWAY_TIMEOUT,
            EnvError::Protocol(_) => StatusCode::BAD_GATEWAY,
        };
        (status, error.to_string()).into_response()
    }
}

/// The environment relay's route, outside the guard like CI's.
pub(crate) struct EnvRoutes;

impl EnvRoutes {
    pub(crate) fn t3code_env_router(state: AppState) -> Router {
        Router::new()
            .route("/t3code/env", post(EnvReq::answer))
            .layer(DefaultBodyLimit::max(BodyLimit::Bytes as usize))
            .with_state(state)
    }
}
