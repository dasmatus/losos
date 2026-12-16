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
    pub name: String,
    pub street: String,
    pub city: String,
    pub postal: String,
    /// ISO 3166-1 alpha-2, one of the catalogue's countries.
    pub country: String,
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwarePayment {
    pub tx: String,
    pub network: String,
    pub paid_at: u64,
}

/// One hardware order, as the ledger keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareOrder {
    pub buyer: String,
    pub lines: Vec<Line>,
    /// Minor units of `currency`, priced by the edge.
    pub amount: u64,
    pub currency: String,
    pub ship: Shipping,
    /// The EVM address the payment comes from.
    pub from: String,
    pub created_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid: Option<HardwarePayment>,
}

/// `POST /market/hardware/orders`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewHardwareOrder {
    pub items: Vec<Line>,
    pub ship: Shipping,
    pub from: String,
}

/// What to pay and where: a plain USDC transfer to `treasury` on one of
/// the chains.
#[derive(Debug, Serialize)]
pub struct HardwareInvoice {
    pub order_id: String,
    pub amount: u64,
    pub currency: String,
    pub chains: Vec<ChainPublic>,
}

/// `POST /market/hardware/pay`'s answer.
#[derive(Debug, Serialize)]
pub struct HardwareReceipt {
    pub order_id: String,
    pub paid: bool,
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
