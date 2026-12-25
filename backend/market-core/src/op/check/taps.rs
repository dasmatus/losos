//! The checks of model taps, rented compute, uploads and the on-ramp
//! before they leave the box.

use crate::Op;
use crate::{Amount, Name, Network, Payment, Wallet};

impl Op {
    /// The model taps, rented compute, machine uploads and the on-ramp.
    pub(super) fn validate_taps_and_compute(&self) -> Result<(), &'static str> {
        match self {
            Op::TapQuote {
                model,
                network,
                spend_per_hour,
            } => {
                if !Name::is_model(model) {
                    Err("model is not a model id")
                } else if !Network::new(network.as_deref()).is_well_formed() {
                    Err("network is not a network name")
                } else if !(Amount::LeastSpendPerHour.value()..=Amount::MostSpendPerHour.value())
                    .contains(spend_per_hour)
                {
                    Err("allow between one cent and a hundred dollars per hour")
                } else {
                    Ok(())
                }
            }
            Op::TapConfirm { meter, wallet } => {
                if !Name::is_meter(meter) {
                    Err("meter is not valid")
                } else if Wallet::is_evm_address(wallet) || Wallet::is_solana_address(wallet) {
                    Ok(())
                } else {
                    Err("wallet is not a wallet address")
                }
            }
            Op::TapStop { meter, wallet } => {
                if !Name::is_meter(meter) {
                    Err("meter is not valid")
                } else if wallet
                    .as_deref()
                    .is_none_or(|w| Wallet::is_evm_address(w) || Wallet::is_solana_address(w))
                {
                    Ok(())
                } else {
                    Err("wallet is not a wallet address")
                }
            }
            Op::LlmChat(ask) => ask.validate(),
            Op::Compute(compute) => compute.validate(),
            Op::VmTicket { name, .. } => {
                if Name::is_display_name(name) {
                    Ok(())
                } else {
                    Err("an image's name is 1 to 40 characters")
                }
            }
            Op::VmRemove { upload_id } => {
                if upload_id
                    .strip_prefix("upl_")
                    .is_some_and(Name::is_upload_hex)
                {
                    Ok(())
                } else {
                    Err("upload_id is not valid")
                }
            }
            Op::Onramp { address, euros } => {
                if !Wallet::is_evm_address(address) {
                    Err("address is not an 0x address")
                } else if !Payment::is_euros(euros) {
                    Err("euros is an amount such as 50 or 25.50")
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
}
