//! Where an operation goes on the registrar, and how long the box waits.

use super::Op;

impl Op {
    /// `(method, registrar path)`.
    #[must_use]
    pub fn route(&self) -> (&'static str, &'static str) {
        match self {
            Op::Browse => ("GET", "/market/listings"),
            Op::Account => ("POST", "/market/account"),
            Op::List { .. } => ("POST", "/market/listings"),
            Op::Close { .. } => ("POST", "/market/listings/close"),
            Op::Order { .. } | Op::VmOrder { .. } => ("POST", "/market/orders"),
            Op::Payout { .. } => ("POST", "/market/payout"),
            Op::Confirm { .. } => ("POST", "/market/confirm"),
            Op::FeePay { .. } => ("POST", "/market/fees/pay"),
            Op::Release => ("POST", "/market/sales/release"),
            Op::StorageDoor { .. } => ("POST", "/market/storage-door"),
            Op::CoinKey { .. } => ("POST", "/market/coins/key"),
            Op::CoinPay { .. } => ("POST", "/market/coins/pay"),
            Op::Rpc { .. } => ("POST", "/market/rpc"),
            Op::EscrowDecisions { .. } => ("POST", "/market/escrow/decisions"),
            Op::EscrowSign(_) => ("POST", "/market/escrow/sign"),
            Op::Domains => ("POST", "/domains/list"),
            Op::DomainAdd { .. } => ("POST", "/domains/add"),
            Op::DomainRemove { .. } => ("POST", "/domains/remove"),
            Op::DomainWallet { .. } => ("POST", "/domains/wallet"),
            Op::Hardware => ("GET", "/market/hardware"),
            Op::HardwareOrder(_) => ("POST", "/market/hardware/orders"),
            Op::HardwarePay { .. } => ("POST", "/market/hardware/pay"),
            Op::Deregister => ("POST", "/deregister"),
            Op::VmImages => ("GET", "/market/vm-images"),
            Op::VmStatus => ("POST", "/market/vms/status"),
            Op::VmTicket { .. } => ("POST", "/market/vm-images/ticket"),
            Op::VmRemove { .. } => ("POST", "/market/vm-images/remove"),
            Op::Onramp { .. } => ("POST", "/market/onramp"),
            Op::OnrampStatus { .. } => ("POST", "/market/onramp/status"),
            Op::LlmModels { .. } => ("POST", "/market/llm/models"),
            Op::TapQuote { .. } => ("POST", "/market/taps"),
            Op::TapConfirm { .. } => ("POST", "/market/taps/confirm"),
            Op::TapStop { .. } => ("POST", "/market/taps/stop"),
            Op::LlmChat(_) => ("POST", "/market/llm/chat"),
            Op::Compute(compute) => compute.route(),
        }
    }

    /// Whether this is one of the pay-as-you-go AI routes, whose 503 means
    /// "not right now" (a model loading, a box restarting) rather than "no
    /// market here".
    #[must_use]
    pub fn is_llm(&self) -> bool {
        matches!(
            self,
            Op::LlmModels { .. }
                | Op::TapQuote { .. }
                | Op::TapConfirm { .. }
                | Op::TapStop { .. }
                | Op::LlmChat(_)
        )
    }

    /// How long the box waits for the registrar's answer, seconds.
    #[must_use]
    pub fn timeout_secs(&self) -> u64 {
        match self {
            // A large model split across boxes can take many minutes; the
            // edge gives up after 16 (`ANSWER_SECS` plus a minute in
            // edge/registrar/src/server/llm.rs), so the box waits a little
            // longer and hears the edge's own reason.
            Op::LlmChat(_) => 17 * 60,
            // A confirm reads every tap back from the chain, which the edge
            // allows about 20 s for.
            Op::TapConfirm { .. }
            | Op::TapStop {
                wallet: Some(_), ..
            } => 45,
            // Above the registrar's own budget for its slowest routes
            // (`COIN_ROUTE_TIMEOUT` in edge/registrar/src/server.rs, 20 s),
            // so a slow but successful answer is not dropped here.
            _ => 25,
        }
    }

    /// The most the box reads of the registrar's answer.
    #[must_use]
    pub fn max_reply_bytes(&self) -> usize {
        match self {
            // The edge reads 4 MiB of the head's reply at most.
            Op::LlmChat(_) => 5 * 1024 * 1024,
            // A listing page is small; a registrar that sends more is wrong.
            _ => 1024 * 1024,
        }
    }
}
