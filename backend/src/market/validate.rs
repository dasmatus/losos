//! The checks of escrow, machine, model and compute operations before they
//! leave the box.

use super::{
    base58, eth_address, valid_display_name, valid_euros, valid_id, valid_image, valid_meter,
    valid_model, valid_network, valid_upload_id_hex, valid_user_data, Op, MAX_SPEND_PER_HOUR,
    MAX_VM_REPLICAS, MIN_SPEND_PER_HOUR,
};

impl Op {
    /// The escrow keys, storage doors, machine orders and model lists.
    pub(super) fn validate_escrow_and_machines(&self) -> Result<(), &'static str> {
        match self {
            Op::EscrowDecisions { evm, solana } => {
                if eth_address(evm) && base58(solana, 32) {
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
                if !crate::backup::order_ok(order_id) {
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
                if !valid_id(listing_id) {
                    Err("listing_id is not valid")
                } else if *quantity == 0 || *quantity > MAX_VM_REPLICAS {
                    Err("a machine order has 1 to 10 replicas")
                } else if !valid_image(image) {
                    Err("image is not valid")
                } else if !valid_display_name(name) {
                    Err("a machine's name is 1 to 40 characters")
                } else if user_data.as_deref().is_some_and(|u| !valid_user_data(u)) {
                    Err("cloud-init starts with #cloud-config or #! and is at most 16 KiB")
                } else {
                    Ok(())
                }
            }
            Op::LlmModels { network } => {
                if valid_network(network.as_deref()) {
                    Ok(())
                } else {
                    Err("network is not a network name")
                }
            }
            _ => Ok(()),
        }
    }

    /// The model taps, rented compute, machine uploads and the on-ramp.
    pub(super) fn validate_taps_and_compute(&self) -> Result<(), &'static str> {
        match self {
            Op::TapQuote {
                model,
                network,
                spend_per_hour,
            } => {
                if !valid_model(model) {
                    Err("model is not a model id")
                } else if !valid_network(network.as_deref()) {
                    Err("network is not a network name")
                } else if !(MIN_SPEND_PER_HOUR..=MAX_SPEND_PER_HOUR).contains(spend_per_hour) {
                    Err("allow between one cent and a hundred dollars per hour")
                } else {
                    Ok(())
                }
            }
            Op::TapConfirm { meter, wallet } => {
                if !valid_meter(meter) {
                    Err("meter is not valid")
                } else if eth_address(wallet) || base58(wallet, 32) {
                    Ok(())
                } else {
                    Err("wallet is not a wallet address")
                }
            }
            Op::TapStop { meter, wallet } => {
                if !valid_meter(meter) {
                    Err("meter is not valid")
                } else if wallet
                    .as_deref()
                    .is_none_or(|w| eth_address(w) || base58(w, 32))
                {
                    Ok(())
                } else {
                    Err("wallet is not a wallet address")
                }
            }
            Op::LlmChat(ask) => ask.validate(),
            Op::RentCompute {
                vcpu,
                memory_mib,
                image,
                max_seconds,
                command,
                network,
            } => {
                if *vcpu == 0 || *vcpu > 64 {
                    Err("vcpu must be 1..64")
                } else if *memory_mib == 0 || *memory_mib > 512 * 1024 {
                    Err("memory_mib must be 1..524288")
                } else if image.is_empty() || image.len() > 512 {
                    Err("image must be a non-empty allow-listed reference")
                } else if *max_seconds == 0 || *max_seconds > 24 * 3600 {
                    Err("max_seconds must be 1..86400")
                } else if command.as_ref().is_some_and(|c| c.len() > 64) {
                    Err("command has at most 64 arguments")
                } else if !valid_network(network.as_deref()) {
                    Err("network is not a network name")
                } else {
                    Ok(())
                }
            }
            Op::VmTicket { name, .. } => {
                if valid_display_name(name) {
                    Ok(())
                } else {
                    Err("an image's name is 1 to 40 characters")
                }
            }
            Op::VmRemove { upload_id } => {
                if upload_id
                    .strip_prefix("upl_")
                    .is_some_and(valid_upload_id_hex)
                {
                    Ok(())
                } else {
                    Err("upload_id is not valid")
                }
            }
            Op::Onramp { address, euros } => {
                if !eth_address(address) {
                    Err("address is not an 0x address")
                } else if !valid_euros(euros) {
                    Err("euros is an amount such as 50 or 25.50")
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
}
