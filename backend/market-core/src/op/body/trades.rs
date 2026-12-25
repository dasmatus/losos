//! What a listing, order, payout, payment or compute operation adds to
//! the JSON body it is sent with.

use serde_json::{json, Value};

use crate::Op;

impl Op {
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
            Op::Compute(compute) => compute.extra(),
            _ => json!({}),
        }
    }
}
