//! The passport this edge shows.

use super::{AppState, PassportQuery};
use crate::action::Action;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::Json;

/// The passport this edge shows.
pub(super) struct PassportRoutes;

impl PassportRoutes {
    /// `GET /passport?nonce=<hex>` — the measured settings, the edge key's
    /// signature over the nonce, and the TPM's keys (`crate::gateway`). 404 on
    /// an edge that is not a gateway or not claimed yet, 400 for a nonce it will
    /// not sign.
    pub(super) async fn passport_route(
        State(st): State<AppState>,
        axum::extract::Query(q): axum::extract::Query<PassportQuery>,
    ) -> Response {
        let Some(gw) = &st.gateway else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if !crate::gateway::nonce_ok(&q.nonce) {
            return (
                StatusCode::BAD_REQUEST,
                "nonce must be 32 to 128 hex characters",
            )
                .into_response();
        }
        match gw.hello(&q.nonce).await {
            Ok(Some(hello)) => Json(hello).into_response(),
            Ok(None) => StatusCode::NOT_FOUND.into_response(),
            Err(e) => {
                tracing::error!(target: Action::Passport.target(), "the passport cannot be shown: {e}");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "the gateway's identity is not ready",
                )
                    .into_response()
            }
        }
    }

    /// `POST /passport/attest` — open the box's credential and quote PCRs 4, 11
    /// and 15 (`crate::gateway::Gateway::attest`). One at a time; 503 when the
    /// TPM stays busy.
    pub(super) async fn passport_attest(
        State(st): State<AppState>,
        Json(req): Json<losos_access::gateway::check::AttestRequest>,
    ) -> Response {
        let Some(gw) = &st.gateway else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if gw.measured().is_none() {
            return StatusCode::NOT_FOUND.into_response();
        }
        match gw.attest(req).await {
            Ok(answer) => Json(answer).into_response(),
            Err(e @ crate::gateway::AttestError::BadRequest(_)) => {
                (StatusCode::BAD_REQUEST, e.to_string()).into_response()
            }
            Err(e @ crate::gateway::AttestError::Busy) => {
                (StatusCode::SERVICE_UNAVAILABLE, e.to_string()).into_response()
            }
            Err(e) => {
                tracing::error!(target: Action::Passport.target(), "attestation: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response()
            }
        }
    }

    /// `POST /passport/settings` — new settings, signed by the owner with
    /// `OpenPGP` (`crate::gateway::Claim`). On success the file is written and
    /// the machine reboots to measure it, so the answer is the last thing this
    /// boot says.
    pub(super) fn passport_settings(
        State(st): State<AppState>,
        Json(claim): Json<crate::gateway::Claim>,
    ) -> std::future::Ready<Response> {
        std::future::ready(Self::claimed(&st, &claim))
    }

    fn claimed(st: &AppState, claim: &crate::gateway::Claim) -> Response {
        let Some(gw) = &st.gateway else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let now = i64::try_from(crate::market::now_secs()).unwrap_or(i64::MAX);
        match gw.claim(claim, now) {
            Ok(owner) => Json(serde_json::json!({
                "accepted": true,
                "owner": owner,
                "rebooting": true,
            }))
            .into_response(),
            // JSON like the manage page's other answers: it shows `error`.
            Err(e @ crate::gateway::ClaimError::NotTheOwner) => (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response(),
            Err(e @ crate::gateway::ClaimError::Write(_)) => {
                tracing::error!(target: Action::Passport.target(), "settings: {e}");
                (
                    StatusCode::INSUFFICIENT_STORAGE,
                    Json(serde_json::json!({ "error": e.to_string() })),
                )
                    .into_response()
            }
            Err(e) => (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response(),
        }
    }
}
