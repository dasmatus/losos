//! The bytes a box signs to agree to a move of escrowed USDC, on EVM
//! networks and on Solana.

use alloc::vec;
use alloc::vec::Vec;

use sha3::{Digest, Keccak256};

/// One decision on a deposit in `LososEscrow`.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct EvmDecision {
    chain_id: u64,
    escrow: [u8; 20],
    deposit: u64,
    refund: u64,
}

impl EvmDecision {
    pub(crate) fn keccak(data: &[u8]) -> [u8; 32] {
        Keccak256::digest(data).into()
    }

    /// The EIP-712 digest `LososEscrow.decisionDigest(depositId, refund)`
    /// signs: `Decision(uint256 depositId,uint256 refund)` in the domain
    /// `LososEscrow`, version `2`.
    pub(crate) fn digest(&self) -> [u8; 32] {
        let word = |v: u64| {
            let mut w = [0u8; 32];
            w[24..].copy_from_slice(&v.to_be_bytes());
            w
        };
        let mut domain = Vec::with_capacity(5 * 32);
        domain.extend_from_slice(&Self::keccak(
            b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)",
        ));
        domain.extend_from_slice(&Self::keccak(b"LososEscrow"));
        domain.extend_from_slice(&Self::keccak(b"2"));
        domain.extend_from_slice(&word(self.chain_id));
        let mut contract = [0u8; 32];
        contract[12..].copy_from_slice(&self.escrow);
        domain.extend_from_slice(&contract);
        let mut decision = Vec::with_capacity(3 * 32);
        decision.extend_from_slice(&Self::keccak(b"Decision(uint256 depositId,uint256 refund)"));
        decision.extend_from_slice(&word(self.deposit));
        decision.extend_from_slice(&word(self.refund));
        let mut out = vec![0x19, 0x01];
        out.extend_from_slice(&Self::keccak(&domain));
        out.extend_from_slice(&Self::keccak(&decision));
        Self::keccak(&out)
    }
}

/// One decision on a deposit account of the `losos-escrow` program.
pub(crate) struct Decision;

impl Decision {
    /// What a box signs on Solana: the program's `decision_message`.
    pub(crate) fn solana(deposit: &[u8; 32], refund: u64) -> [u8; 64] {
        let mut message = [0u8; 64];
        message[..24].copy_from_slice(b"losos-escrow decision v1");
        message[24..56].copy_from_slice(deposit);
        message[56..].copy_from_slice(&refund.to_le_bytes());
        message
    }
}
