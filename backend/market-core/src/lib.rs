//! This box's half of the market, with no I/O: each operation lososd relays
//! to the edge, checked before it leaves, how the edge's answers read, and
//! the keys the box signs with. The market itself, its ledger and its escrow
//! are the edge's (`edge/registrar/src/market.rs`).
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod answer;
mod chain;
mod chat;
mod compute;
mod config;
pub mod escrow;
mod hardware_order;
mod limit;
mod monero;
mod name;
mod op;
mod payment;
mod wallet;
mod zcash;

pub use answer::{Outcome, Refused};
pub use chat::ChatAsk;
pub use compute::Compute;
pub use config::Config;
pub use hardware_order::{HardwareOrder, Line, Shipping};
pub use limit::{Amount, Size};
pub use name::Name;
pub use op::Op;
pub use payment::Payment;

pub(crate) use chain::Network;
pub(crate) use monero::MoneroKey;
pub(crate) use wallet::Wallet;
pub(crate) use zcash::ZcashKey;

#[cfg(test)]
mod tests;
