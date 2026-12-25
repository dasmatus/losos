//! The hardware routes: an order priced from the operator's catalogue and
//! its payment, a plain USDC transfer to the treasury
//! (`crate::market::HardwareOrder`). Both take the appliance token.

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use super::{market_tenant, AppState, MarketAuth};
use crate::error::ApiError;
use crate::hardware::Line;
use crate::market::{HardwareInvoice, HardwareReceipt, NewHardwareOrder, Shipping};

/// `POST /market/hardware/orders`.
#[derive(Debug, Deserialize)]
pub(super) struct OrderReq {
    #[serde(flatten)]
    auth: MarketAuth,
    items: Vec<Line>,
    ship: Shipping,
    /// The EVM address the payment will come from.
    from: String,
}

/// `POST /market/hardware/pay`.
#[derive(Debug, Deserialize)]
pub(super) struct PayReq {
    #[serde(flatten)]
    auth: MarketAuth,
    order_id: String,
    tx: String,
    #[serde(default)]
    network: Option<String>,
}

/// The order and what to pay for it.
pub(super) async fn order(
    State(st): State<AppState>,
    Json(req): Json<OrderReq>,
) -> Result<(StatusCode, Json<HardwareInvoice>), ApiError> {
    let market = market_tenant(&st, &req.auth).await?;
    let order = NewHardwareOrder::build()
        .items(req.items)
        .ship(req.ship)
        .from(req.from)
        .done();
    let invoice = market.order_hardware(&req.auth.appliance_id, order).await?;
    Ok((StatusCode::CREATED, Json(invoice)))
}

/// Count a mined USDC transfer as the order's payment.
pub(super) async fn pay(
    State(st): State<AppState>,
    Json(req): Json<PayReq>,
) -> Result<Json<HardwareReceipt>, ApiError> {
    let market = market_tenant(&st, &req.auth).await?;
    let receipt = market
        .pay_hardware(
            &req.auth.appliance_id,
            &req.order_id,
            &req.tx,
            req.network.as_deref(),
        )
        .await?;
    Ok(Json(receipt))
}
