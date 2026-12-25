//! The instruction that proves a signature.

use super::ED25519;
use solana_instruction::Instruction;
use solana_keypair::Keypair;
use solana_signer::Signer;

/// An Ed25519 signature-check instruction for `message` signed by `key`,
/// with the signature, key and message all named by `index` (`u16::MAX` is
/// the instruction's own data).
pub(super) fn ed25519_ix(key: &Keypair, message: &[u8], index: u16) -> Instruction {
    let signature = key.sign_message(message);
    let (key_at, sig_at, message_at) = (16u16, 48u16, 112u16);
    let mut data = vec![1u8, 0];
    for v in [
        sig_at,
        index,
        key_at,
        index,
        message_at,
        u16::try_from(message.len()).unwrap(),
        index,
    ] {
        data.extend_from_slice(&v.to_le_bytes());
    }
    data.extend_from_slice(key.pubkey().as_ref());
    data.extend_from_slice(signature.as_ref());
    data.extend_from_slice(message);
    Instruction {
        program_id: ED25519,
        accounts: vec![],
        data,
    }
}
