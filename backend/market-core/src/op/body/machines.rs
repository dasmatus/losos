//! What a model, machine, on-ramp, hardware or domain operation adds to
//! the JSON body it is sent with.

use serde_json::{json, Value};

use crate::Op;

impl Op {
    /// What a model, machine, on-ramp, hardware or domain operation adds to the body.
    pub(super) fn extra_of_machines_and_domains(&self) -> Value {
        match self {
            Op::LlmModels {
                network: Some(name),
            } => json!({ "network": name }),
            Op::TapQuote {
                model,
                network,
                spend_per_hour,
            } => {
                let mut doc = json!({ "model": model, "spendPerHour": spend_per_hour });
                if let Some(name) = network {
                    doc["network"] = json!(name);
                }
                doc
            }
            Op::TapConfirm { meter, wallet }
            | Op::TapStop {
                meter,
                wallet: Some(wallet),
            } => json!({ "meter": meter, "wallet": wallet }),
            Op::TapStop {
                meter,
                wallet: None,
            } => json!({ "meter": meter }),
            Op::LlmChat(ask) => ask.body(),
            Op::VmOrder {
                listing_id,
                quantity,
                image,
                name,
                user_data,
            } => {
                let mut order = json!({
                    "listing_id": listing_id,
                    "quantity": quantity,
                    "image": image,
                    "name": name.trim(),
                });
                if let Some(given) = user_data {
                    order["user_data"] = json!(given);
                }
                order
            }
            Op::VmTicket { name, efi } => json!({ "name": name.trim(), "efi": efi }),
            Op::VmRemove { upload_id } => json!({ "upload_id": upload_id }),
            Op::StorageDoor { order_id, door } => json!({ "order_id": order_id, "door": door }),
            Op::Onramp { address, euros } => json!({ "address": address, "euros": euros }),
            Op::OnrampStatus { order_id } => json!({ "order_id": order_id }),
            Op::HardwareOrder(order) => serde_json::to_value(order).unwrap_or_default(),
            Op::HardwarePay {
                order_id,
                tx,
                network,
            }
            | Op::Confirm {
                order_id,
                tx,
                network,
            } => {
                let mut doc = json!({ "order_id": order_id, "tx": tx });
                if let Some(name) = network {
                    doc["network"] = json!(name);
                }
                doc
            }
            Op::DomainAdd { domain } | Op::DomainRemove { domain } => json!({ "domain": domain }),
            Op::DomainWallet {
                address: Some(address),
                signature: Some(signature),
            } => json!({ "address": address, "signature": signature }),
            _ => json!({}),
        }
    }
}
