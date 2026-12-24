//! The checks of on-ramp, hardware, domain and listing operations before
//! they leave the box.

use super::{
    base58, coin_key, eth_address, eth_hash, eth_signature, is_solana, network_key, valid_domain,
    valid_id, Op, COINS, MAX_CAPACITY, MAX_QUANTITY, MAX_UNIT_PRICE,
};

impl Op {
    /// The on-ramp status, hardware orders and domains.
    pub(super) fn validate_onramp_and_hardware(&self) -> Result<(), &'static str> {
        match self {
            Op::OnrampStatus { order_id } => {
                if order_id.len() == 32
                    && order_id
                        .bytes()
                        .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                {
                    Ok(())
                } else {
                    Err("order_id is not valid")
                }
            }
            Op::HardwareOrder(order) => order.validate(),
            Op::HardwarePay {
                order_id,
                tx,
                network,
            } => {
                let id = order_id.strip_prefix("hw_").unwrap_or("");
                if id.len() != 24 || !id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                    Err("order_id is not valid")
                } else if network.as_deref().is_some_and(|n| !network_key(n))
                    || is_solana(network.as_deref())
                {
                    Err("hardware is paid in USDC on an EVM network")
                } else if !eth_hash(tx) {
                    Err("tx is not a transaction hash")
                } else {
                    Ok(())
                }
            }
            Op::DomainWallet { address, signature } => match (address, signature) {
                (None, None) => Ok(()),
                (Some(a), Some(sig)) => {
                    if !eth_address(a) {
                        Err("address is not an 0x address")
                    } else if !eth_signature(sig) {
                        Err("signature is not a wallet signature")
                    } else {
                        Ok(())
                    }
                }
                _ => Err("send the address with its signature, or neither to unbind"),
            },
            Op::DomainAdd { domain } | Op::DomainRemove { domain } => {
                if valid_domain(domain) {
                    Ok(())
                } else {
                    Err("a domain name has only letters, digits, hyphens and dots, such as cloud.example.org")
                }
            }
            _ => Ok(()),
        }
    }

    /// Listings, orders, payout addresses and coin keys.
    pub(super) fn validate_listings(&self) -> Result<(), &'static str> {
        match self {
            Op::Payout {
                box_uuid: Some(u), ..
            }
            | Op::CoinKey {
                box_uuid: Some(u), ..
            } if !crate::recovery::Code::is_well_formed(u) => Err("box_uuid is not a UUID"),
            Op::List {
                kind,
                unit_price,
                capacity,
            } => {
                if !matches!(kind.as_str(), "storage" | "compute" | "vm") {
                    Err("kind must be 'storage', 'compute' or 'vm'")
                } else if *unit_price == 0 || *unit_price > MAX_UNIT_PRICE {
                    Err("unit_price is out of range")
                } else if *capacity == 0 || *capacity > MAX_CAPACITY {
                    Err("capacity is out of range")
                } else {
                    Ok(())
                }
            }
            Op::Close { listing_id } => {
                if valid_id(listing_id) {
                    Ok(())
                } else {
                    Err("listing_id is not valid")
                }
            }
            Op::Order {
                listing_id,
                quantity,
            } => {
                if !valid_id(listing_id) {
                    Err("listing_id is not valid")
                } else if *quantity == 0 || *quantity > MAX_QUANTITY {
                    Err("quantity is out of range")
                } else {
                    Ok(())
                }
            }
            Op::Payout {
                address,
                signature,
                family,
                ..
            } => match family.as_deref() {
                None | Some("evm") => {
                    if !eth_address(address) {
                        Err("address is not an 0x address")
                    } else if !eth_signature(signature) {
                        Err("signature is not a wallet signature")
                    } else {
                        Ok(())
                    }
                }
                Some("solana") => {
                    if !base58(address, 32) {
                        Err("address is not a Solana address")
                    } else if !base58(signature, 64) {
                        Err("signature is not a wallet signature")
                    } else {
                        Ok(())
                    }
                }
                Some(_) => Err("family is evm or solana"),
            },
            Op::CoinKey {
                coin,
                key,
                view_key,
                ..
            } => match (coin.as_str(), view_key) {
                ("xmr", Some(view_key)) => crate::monero_key::check(key, view_key),
                ("xmr", None) => Err("view_key is required for Monero"),
                (_, Some(_)) => Err("view_key is only for Monero"),
                ("zec", None) => crate::zcash_key::check(key),
                (c, None) if !COINS.contains(&c) => Err("coin is not one the market takes"),
                (_, None) if !coin_key(key) => {
                    Err("key is not an extended public key or a descriptor")
                }
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }
}
