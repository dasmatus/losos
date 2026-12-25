//! The checks of escrow, storage door and machine operations before they
//! leave the box.

use crate::Op;
use losos_state_core::backup::Door;

use crate::{Amount, Name, Network, Wallet};

impl Op {
    /// The escrow keys, storage doors, machine orders and model lists.
    pub(super) fn validate_escrow_and_machines(&self) -> Result<(), &'static str> {
        match self {
            Op::EscrowDecisions { evm, solana } => {
                if Wallet::is_evm_address(evm) && Wallet::is_solana_address(solana) {
                    Ok(())
                } else {
                    Err("the escrow keys are not keys")
                }
            }
            Op::EscrowSign(body) => {
                if body.is_object() && body["signature"].is_string() {
                    Ok(())
                } else {
                    Err("the escrow signature is not one")
                }
            }
            Op::StorageDoor { order_id, door } => {
                if !Door::is_order(order_id) {
                    Err("order_id is not valid")
                } else if door.len() != 64
                    || !door
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                {
                    Err("door is not a SHA-256 in hex")
                } else {
                    Ok(())
                }
            }
            Op::VmOrder {
                listing_id,
                quantity,
                image,
                name,
                user_data,
            } => {
                if !Name::is_id(listing_id) {
                    Err("listing_id is not valid")
                } else if *quantity == 0 || *quantity > Amount::Replicas.value() {
                    Err("a machine order has 1 to 10 replicas")
                } else if !Name::is_image(image) {
                    Err("image is not valid")
                } else if !Name::is_display_name(name) {
                    Err("a machine's name is 1 to 40 characters")
                } else if user_data.as_deref().is_some_and(|u| !Name::is_user_data(u)) {
                    Err("cloud-init starts with #cloud-config or #! and is at most 16 KiB")
                } else {
                    Ok(())
                }
            }
            Op::LlmModels { network } => {
                if Network::new(network.as_deref()).is_well_formed() {
                    Ok(())
                } else {
                    Err("network is not a network name")
                }
            }
            _ => Ok(()),
        }
    }
}
