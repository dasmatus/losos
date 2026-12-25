//! Which check each operation goes through before it leaves the box.

use super::Op;

mod machines;
mod payments;
mod taps;
mod trades;
mod wallets;

impl Op {
    /// Refuse an operation before it leaves the box.
    ///
    /// # Errors
    /// A sentence naming what was wrong, suitable for a 400.
    pub fn validate(&self) -> Result<(), &'static str> {
        match self {
            Op::EscrowDecisions { .. }
            | Op::EscrowSign(..)
            | Op::Browse
            | Op::Account
            | Op::Domains
            | Op::Hardware
            | Op::Deregister
            | Op::Release
            | Op::VmImages
            | Op::VmStatus
            | Op::StorageDoor { .. }
            | Op::VmOrder { .. }
            | Op::LlmModels { .. } => self.validate_escrow_and_machines(),
            Op::TapQuote { .. }
            | Op::TapConfirm { .. }
            | Op::TapStop { .. }
            | Op::LlmChat(..)
            | Op::Compute(_)
            | Op::VmTicket { .. }
            | Op::VmRemove { .. }
            | Op::Onramp { .. } => self.validate_taps_and_compute(),
            Op::OnrampStatus { .. }
            | Op::HardwareOrder(..)
            | Op::HardwarePay { .. }
            | Op::DomainWallet { .. }
            | Op::DomainAdd { .. }
            | Op::DomainRemove { .. } => self.validate_onramp_and_hardware(),
            Op::Payout { .. }
            | Op::CoinKey { .. }
            | Op::List { .. }
            | Op::Close { .. }
            | Op::Order { .. } => self.validate_listings(),
            Op::CoinPay { .. } | Op::Confirm { .. } | Op::FeePay { .. } | Op::Rpc { .. } => {
                self.validate_payments()
            }
        }
    }
}
