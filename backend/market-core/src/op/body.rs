//! The whole JSON body of an operation: this box's credentials and what
//! the operation adds.

use alloc::string::{String, ToString};

use serde_json::json;

use super::Op;

mod machines;
mod trades;

impl Op {
    /// This payout address or coin key, sent as this box: `box_uuid` becomes
    /// the one `uuid` derives, whatever the caller put there. `None` for every
    /// other operation.
    /// # Errors
    /// When `uuid` fails (the recovery code cannot be read).
    pub fn with_box_uuid(
        &self,
        uuid: impl FnOnce() -> anyhow::Result<String>,
    ) -> anyhow::Result<Option<Op>> {
        let mut tagged = self.clone();
        match &mut tagged {
            Op::Payout { box_uuid, .. } | Op::CoinKey { box_uuid, .. } => {
                *box_uuid = Some(uuid()?);
                Ok(Some(tagged))
            }
            _ => Ok(None),
        }
    }

    /// The JSON body, credentials included, or `None` for the anonymous GET.
    ///
    /// The token is in the body and the body goes to curl on stdin, so it is
    /// never in an argument vector, where `ps` would show it.
    #[must_use]
    pub fn body(&self, appliance_id: &str, token: &str) -> Option<String> {
        let mut doc = json!({ "appliance_id": appliance_id, "token": token });
        let extra = match self {
            Op::Browse | Op::Hardware | Op::VmImages => return None,
            Op::LlmModels { .. }
            | Op::TapQuote { .. }
            | Op::TapConfirm { .. }
            | Op::TapStop { .. }
            | Op::LlmChat(..)
            | Op::VmOrder { .. }
            | Op::VmTicket { .. }
            | Op::VmRemove { .. }
            | Op::StorageDoor { .. }
            | Op::Onramp { .. }
            | Op::OnrampStatus { .. }
            | Op::HardwareOrder(..)
            | Op::HardwarePay { .. }
            | Op::Confirm { .. }
            | Op::DomainAdd { .. }
            | Op::DomainRemove { .. }
            | Op::DomainWallet { .. }
            | Op::Account
            | Op::Domains
            | Op::Deregister
            | Op::Release
            | Op::VmStatus => self.extra_of_machines_and_domains(),
            Op::List { .. }
            | Op::Close { .. }
            | Op::Order { .. }
            | Op::Payout { .. }
            | Op::CoinKey { .. }
            | Op::CoinPay { .. }
            | Op::FeePay { .. }
            | Op::EscrowDecisions { .. }
            | Op::EscrowSign(..)
            | Op::Rpc { .. }
            | Op::Compute(_) => self.extra_of_trades(),
        };
        if let (Some(fields), Some(more)) = (doc.as_object_mut(), extra.as_object()) {
            fields.extend(more.clone());
        }
        Some(doc.to_string())
    }
}
