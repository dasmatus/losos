//! `POST /market/storage-door`: the buyer sets the key of its bought
//! storage's backup door. 204 set; 404 not the caller's running storage; 400
//! a key of the wrong shape.

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use crate::action::Action;
use crate::error::ApiError;
use crate::server::{market_tenant, AppState, MarketAuth};

/// The call's body.
#[derive(Debug, Deserialize)]
pub(in crate::server) struct DoorReq {
    #[serde(flatten)]
    auth: MarketAuth,
    order_id: String,
    /// [`Asked::key_of`] the box's secret; the secret never leaves the box.
    door: String,
}

impl DoorReq {
    pub(in crate::server) async fn set(
        State(st): State<AppState>,
        Json(req): Json<Self>,
    ) -> Result<StatusCode, ApiError> {
        let market = market_tenant(&st, &req.auth).await?;
        let buyer = &req.auth.appliance_id;
        market.set_door(&req.order_id, buyer, &req.door).await?;
        tracing::info!(
            target: Action::Market.target(),
            "{buyer} set the backup door of {}",
            req.order_id,
        );
        Ok(StatusCode::NO_CONTENT)
    }
}
