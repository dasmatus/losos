//! The checks of payment operations before they leave the box.

use crate::Op;
use crate::{Name, Network, Payment, Wallet};

impl Op {
    /// Coin payments, confirmations, fees and RPC calls.
    pub(super) fn validate_payments(&self) -> Result<(), &'static str> {
        match self {
            Op::CoinPay { order_id, coin } => {
                if !Name::is_id(order_id) {
                    Err("order_id is not valid")
                } else if !Payment::takes_coin(coin) {
                    Err("coin is not one the market takes")
                } else {
                    Ok(())
                }
            }
            Op::Confirm {
                order_id,
                tx,
                network,
            } => {
                let tx_ok = if Network::new(network.as_deref()).is_solana() {
                    Wallet::is_solana_signature(tx)
                } else {
                    Wallet::is_evm_hash(tx)
                };
                if !Name::is_id(order_id) {
                    Err("order_id is not valid")
                } else if !Network::new(network.as_deref()).is_well_formed() {
                    Err("network is not a network name")
                } else if !tx_ok {
                    Err("tx is not a transaction hash")
                } else {
                    Ok(())
                }
            }
            Op::FeePay { tx, network } => {
                if !Network::new(network.as_deref()).is_well_formed() {
                    Err("network is not a network name")
                } else if Network::new(network.as_deref()).is_solana() {
                    Err("coin fees are paid in USDC on an EVM network")
                } else if !Wallet::is_evm_hash(tx) {
                    Err("tx is not a transaction hash")
                } else {
                    Ok(())
                }
            }
            Op::Rpc {
                method,
                params,
                network,
            } => {
                if !Network::new(network.as_deref()).is_well_formed() {
                    Err("network is not a network name")
                } else if !Network::new(network.as_deref()).relays(method) {
                    Err("that chain method is not forwarded")
                } else if !params.starts_with('[') || params.len() > 8_000 {
                    Err("chain params must be a short array")
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
}
