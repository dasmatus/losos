//! The checks of payment operations before they leave the box.

use super::{
    base58, eth_hash, is_solana, network_key, valid_id, Op, COINS, ENS_CCIP_METHOD, RPC_METHODS,
    SOLANA_METHODS,
};

impl Op {
    /// Coin payments, confirmations, fees and RPC calls.
    pub(super) fn validate_payments(&self) -> Result<(), &'static str> {
        match self {
            Op::CoinPay { order_id, coin } => {
                if !valid_id(order_id) {
                    Err("order_id is not valid")
                } else if !COINS.contains(&coin.as_str()) {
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
                let tx_ok = if is_solana(network.as_deref()) {
                    base58(tx, 64)
                } else {
                    eth_hash(tx)
                };
                if !valid_id(order_id) {
                    Err("order_id is not valid")
                } else if network.as_deref().is_some_and(|n| !network_key(n)) {
                    Err("network is not a network name")
                } else if !tx_ok {
                    Err("tx is not a transaction hash")
                } else {
                    Ok(())
                }
            }
            Op::FeePay { tx, network } => {
                if network.as_deref().is_some_and(|n| !network_key(n)) {
                    Err("network is not a network name")
                } else if is_solana(network.as_deref()) {
                    Err("coin fees are paid in USDC on an EVM network")
                } else if !eth_hash(tx) {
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
                let methods = if is_solana(network.as_deref()) {
                    SOLANA_METHODS
                } else {
                    RPC_METHODS
                };
                // An offchain name lookup goes to ENS's gateway through the
                // edge's ENS endpoint, never to a payment network.
                let ccip = method == ENS_CCIP_METHOD && network.as_deref() == Some("ens");
                if network.as_deref().is_some_and(|n| !network_key(n)) {
                    Err("network is not a network name")
                } else if !ccip && !methods.contains(&method.as_str()) {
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
