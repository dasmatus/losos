//! `POST /t3code`: whether this edge hosts T3 Code for the box that asks,
//! how its sign-in stands, and the box's own share of the work. 404 for a
//! box that is not listed, as on an edge that hosts none.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::{authenticate, AppState, HeartbeatReq};
use crate::error::ApiError;

#[path = "t3code_env.rs"]
pub(super) mod t3code_env;

/// The call's body.
#[derive(Debug, Deserialize)]
pub(super) struct T3Req {
    appliance_id: String,
    token: String,
}

impl T3Req {
    pub(super) async fn answer(
        State(st): State<AppState>,
        Json(req): Json<Self>,
    ) -> Result<Response, ApiError> {
        authenticate(&st, &req.appliance_id, &req.token).await?;
        let Some(t3code) = &st.t3code else {
            return Ok(StatusCode::NOT_FOUND.into_response());
        };
        Ok(match t3code.view(&req.appliance_id).await {
            Some(view) => Json(view).into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        })
    }
}

impl AppState {
    /// Keep the load a heartbeat carries, for failover and for T3 Code.
    pub(super) async fn note_load(&self, beat: &HeartbeatReq) {
        let now = std::time::Instant::now();
        self.failover
            .record(beat.appliance_id(), beat.load(), beat.hive().clone(), now)
            .await;
        if let Some(t3code) = &self.t3code {
            t3code.note(beat.appliance_id(), beat.load());
        }
        self.note_people(beat);
    }
}
