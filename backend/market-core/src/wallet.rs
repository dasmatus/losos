//! The shapes of wallet addresses, transaction hashes and signatures on EVM
//! networks and Solana.

/// Whether a text has the shape of something a wallet makes.
pub(crate) struct Wallet;

impl Wallet {
    fn is_evm_hex(raw: &str, digits: usize) -> bool {
        raw.strip_prefix("0x")
            .is_some_and(|hex| hex.len() == digits && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    }

    pub(crate) fn is_evm_address(raw: &str) -> bool {
        Self::is_evm_hex(raw, 40)
    }

    pub(crate) fn is_evm_hash(raw: &str) -> bool {
        Self::is_evm_hex(raw, 64)
    }

    pub(crate) fn is_evm_signature(raw: &str) -> bool {
        Self::is_evm_hex(raw, 130)
    }

    fn is_base58(raw: &str) -> bool {
        raw.bytes()
            .all(|b| b.is_ascii_alphanumeric() && !matches!(b, b'0' | b'O' | b'I' | b'l'))
    }

    /// Base58 of a 32-byte key.
    pub(crate) fn is_solana_address(raw: &str) -> bool {
        (32..=44).contains(&raw.len()) && Self::is_base58(raw)
    }

    /// Base58 of a 64-byte signature, which also names a transaction.
    pub(crate) fn is_solana_signature(raw: &str) -> bool {
        (64..=88).contains(&raw.len()) && Self::is_base58(raw)
    }
}
