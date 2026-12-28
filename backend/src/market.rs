//! The market as lososd reaches it: `losos-market-core` holds the operations,
//! their checks and the escrow keys; this adds what only the box can answer.

pub use losos_market_core::{
    ChatAsk, Compute, Config, HardwareOrder, Name, Op, Outcome, Payment, Refused,
};

/// Reads the registrar's address and this box's name and token there from
/// lososd's environment.
pub struct ConfigEnv;

impl ConfigEnv {
    #[must_use]
    pub fn read() -> Option<Config> {
        Config::from_lookup(|name| std::env::var(name).ok())
    }
}
