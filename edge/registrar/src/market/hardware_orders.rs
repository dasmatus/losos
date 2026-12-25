//! Hardware orders paid in USDC. The box names the cart, the address to ship
//! to and the wallet it pays from; the edge prices the cart from the
//! operator's catalogue and counts one plain USDC transfer from that wallet
//! to the treasury. The platform sells its own goods, so nothing is held in
//! escrow. Paid orders stay in the ledger, which is where the operator ships
//! them from.

use serde::{Deserialize, Serialize};

use super::{MarketError, MarketState};
use crate::hardware::Line;
use crate::stablecoin::ChainPublic;

mod pay;

/// Bounds of a hardware order.
#[derive(Debug, Clone, Copy)]
enum Limit {
    /// An unpaid order is dropped a week after it was made.
    PendingSecs,
    /// Characters in one line of a shipping address.
    Field,
}

impl Limit {
    fn value(self) -> u64 {
        match self {
            Self::PendingSecs => 7 * 24 * 3600,
            Self::Field => 120,
        }
    }
}

/// Where the order ships. Every field is one line of plain text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shipping {
    name: String,
    street: String,
    city: String,
    postal: String,
    /// ISO 3166-1 alpha-2, one of the catalogue's countries.
    country: String,
}

impl Shipping {
    fn line_ok(text: &str) -> bool {
        let count = u64::try_from(text.chars().count()).unwrap_or(u64::MAX);
        !text.trim().is_empty()
            && count <= Limit::Field.value()
            && !text.chars().any(char::is_control)
    }

    fn check(&self, countries: &[String]) -> Result<(), MarketError> {
        let lines = [&self.name, &self.street, &self.city, &self.postal];
        if !lines.iter().all(|line| Self::line_ok(line)) {
            return Err(MarketError::Invalid("the shipping address is incomplete"));
        }
        if !countries.contains(&self.country) {
            return Err(MarketError::Invalid(
                "the edge does not ship to that country",
            ));
        }
        Ok(())
    }
}

/// The transfer that paid a hardware order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(tx))]
pub struct HardwarePayment {
    tx: String,
    network: String,
    paid_at: u64,
}

/// One hardware order, as the ledger keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(paid))]
pub struct HardwareOrder {
    buyer: String,
    lines: Vec<Line>,
    /// Minor units of `currency`, priced by the edge.
    amount: u64,
    currency: String,
    ship: Shipping,
    /// The EVM address the payment comes from.
    from: String,
    created_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    paid: Option<HardwarePayment>,
}

/// `POST /market/hardware/orders`.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(build)]
#[serde(deny_unknown_fields)]
pub struct NewHardwareOrder {
    items: Vec<Line>,
    ship: Shipping,
    from: String,
}

/// What to pay and where: a plain USDC transfer to `treasury` on one of
/// the chains.
#[derive(Debug, Serialize)]
pub struct HardwareInvoice {
    order_id: String,
    amount: u64,
    currency: String,
    chains: Vec<ChainPublic>,
}

/// `POST /market/hardware/pay`'s answer.
#[derive(Debug, Serialize)]
pub struct HardwareReceipt {
    order_id: String,
    paid: bool,
}

impl MarketState {
    /// Drop unpaid hardware orders older than a week.
    fn drop_stale_hardware(&mut self, now: u64) {
        self.hardware_orders.retain(|_, order| {
            order.paid.is_some()
                || now.saturating_sub(order.created_at) < Limit::PendingSecs.value()
        });
    }
}
