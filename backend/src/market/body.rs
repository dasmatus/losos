//! What each operation adds to the JSON body it is sent with.

use super::Op;
use serde_json::{json, Value};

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

    /// What a listing, order, payout, payment or compute operation adds to the body.
    pub(super) fn extra_of_trades(&self) -> Value {
        match self {
            Op::List {
                kind,
                unit_price,
                capacity,
            } => json!({ "kind": kind, "unit_price": unit_price, "capacity": capacity }),
            Op::Close { listing_id } => json!({ "listing_id": listing_id }),
            Op::Order {
                listing_id,
                quantity,
            } => json!({ "listing_id": listing_id, "quantity": quantity }),
            Op::Payout {
                address,
                signature,
                family,
                box_uuid,
            } => {
                let mut doc = json!({ "address": address, "signature": signature });
                if let Some(family) = family {
                    doc["family"] = json!(family);
                }
                if let Some(given) = box_uuid {
                    doc["box_uuid"] = json!(given);
                }
                doc
            }
            Op::CoinKey {
                coin,
                key,
                view_key,
                box_uuid,
            } => {
                let mut doc = json!({ "coin": coin, "key": key });
                if let Some(view) = view_key {
                    doc["view_key"] = json!(view);
                }
                if let Some(given) = box_uuid {
                    doc["box_uuid"] = json!(given);
                }
                doc
            }
            Op::CoinPay { order_id, coin } => json!({ "order_id": order_id, "coin": coin }),
            Op::FeePay { tx, network } => {
                let mut doc = json!({ "tx": tx });
                if let Some(name) = network {
                    doc["network"] = json!(name);
                }
                doc
            }
            Op::EscrowDecisions { evm, solana } => json!({ "evm": evm, "solana": solana }),
            Op::EscrowSign(body) => body.clone(),
            Op::Rpc {
                method,
                params,
                network,
            } => {
                let parsed = serde_json::from_str::<Value>(params).unwrap_or_else(|_| json!([]));
                let mut doc = json!({ "method": method, "params": parsed });
                if let Some(name) = network {
                    doc["network"] = json!(name);
                }
                doc
            }
            Op::RentCompute {
                vcpu,
                memory_mib,
                image,
                max_seconds,
                command,
                network,
            } => {
                let mut doc = json!({
                    "vcpu": vcpu,
                    "memory_mib": memory_mib,
                    "image": image,
                    "max_seconds": max_seconds,
                });
                if let Some(line) = command {
                    doc["command"] = json!(line);
                }
                if let Some(name) = network {
                    doc["network"] = json!(name);
                }
                doc
            }

            _ => json!({}),
        }
    }
}
