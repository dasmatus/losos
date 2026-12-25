//! The checks of the on-ramp's status, hardware orders and domains before
//! they leave the box.

use crate::Op;
use crate::{Name, Network, Wallet};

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
                } else if !Network::new(network.as_deref()).is_well_formed()
                    || Network::new(network.as_deref()).is_solana()
                {
                    Err("hardware is paid in USDC on an EVM network")
                } else if !Wallet::is_evm_hash(tx) {
                    Err("tx is not a transaction hash")
                } else {
                    Ok(())
                }
            }
            Op::DomainWallet { address, signature } => match (address, signature) {
                (None, None) => Ok(()),
                (Some(a), Some(sig)) => {
                    if !Wallet::is_evm_address(a) {
                        Err("address is not an 0x address")
                    } else if !Wallet::is_evm_signature(sig) {
                        Err("signature is not a wallet signature")
                    } else {
                        Ok(())
                    }
                }
                _ => Err("send the address with its signature, or neither to unbind"),
            },
            Op::DomainAdd { domain } | Op::DomainRemove { domain } => {
                if Name::is_domain(domain) {
                    Ok(())
                } else {
                    Err("a domain name has only letters, digits, hyphens and dots, such as cloud.example.org")
                }
            }
            _ => Ok(()),
        }
    }
}
