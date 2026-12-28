//! The checks of listings, orders, payout addresses and coin keys before
//! they leave the box.

use crate::Op;
use losos_state_core::recovery::Code;

use crate::{Amount, MoneroKey, Name, Payment, Wallet, ZcashKey};

impl Op {
    /// Listings, orders, payout addresses and coin keys.
    pub(super) fn validate_listings(&self) -> Result<(), &'static str> {
        match self {
            Op::Payout {
                box_uuid: Some(u), ..
            }
            | Op::CoinKey {
                box_uuid: Some(u), ..
            } if !Code::is_well_formed(u) => Err("box_uuid is not a UUID"),
            Op::List {
                kind,
                unit_price,
                capacity,
            } => {
                if !matches!(kind.as_str(), "storage" | "compute" | "vm") {
                    Err("kind must be 'storage', 'compute' or 'vm'")
                } else if *unit_price == 0 || *unit_price > Amount::UnitPrice.value() {
                    Err("unit_price is out of range")
                } else if *capacity == 0 || *capacity > Amount::Capacity.value() {
                    Err("capacity is out of range")
                } else {
                    Ok(())
                }
            }
            Op::Close { listing_id } => {
                if Name::is_id(listing_id) {
                    Ok(())
                } else {
                    Err("listing_id is not valid")
                }
            }
            Op::Order {
                listing_id,
                quantity,
            } => {
                if !Name::is_id(listing_id) {
                    Err("listing_id is not valid")
                } else if *quantity == 0 || *quantity > Amount::Quantity.value() {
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
                    if !Wallet::is_evm_address(address) {
                        Err("address is not an 0x address")
                    } else if !Wallet::is_evm_signature(signature) {
                        Err("signature is not a wallet signature")
                    } else {
                        Ok(())
                    }
                }
                Some("solana") => {
                    if !Wallet::is_solana_address(address) {
                        Err("address is not a Solana address")
                    } else if !Wallet::is_solana_signature(signature) {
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
                ("xmr", Some(view_key)) => MoneroKey::check(key, view_key),
                ("xmr", None) => Err("view_key is required for Monero"),
                (_, Some(_)) => Err("view_key is only for Monero"),
                ("zec", None) => ZcashKey::check(key),
                (c, None) if !Payment::takes_coin(c) => Err("coin is not one the market takes"),
                (_, None) if !Payment::is_watch_key(key) => {
                    Err("key is not an extended public key or a descriptor")
                }
                _ => Ok(()),
            },
            _ => Ok(()),
        }
    }
}
