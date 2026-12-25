//! A wallet's signature and a test network, for tests across the crate.

use k256::ecdsa::SigningKey;

use super::{network, personal_sign_hash, to_hex, UsdcChain, UsdcOpts};

/// Sign `message` the way a wallet's `personal_sign` does. Tests only: the
/// registrar never holds a key, so this is not available outside the suite.
pub(crate) fn sign_personal(secret: &[u8; 32], message: &[u8]) -> String {
    let key = SigningKey::from_bytes(secret.into()).expect("key");
    let (signature, recid) = key.sign_prehash_recoverable(&personal_sign_hash(message));
    let mut bytes = [0u8; 65];
    bytes[..64].copy_from_slice(&signature.to_bytes());
    bytes[64] = u8::from(recid) + 27;
    format!("0x{}", to_hex(&bytes))
}

/// One Base Sepolia network with an escrow, for tests.
pub(crate) fn sepolia_opts() -> UsdcOpts {
    UsdcOpts {
        chains: vec![UsdcChain {
            network: network("base-sepolia").unwrap(),
            rpc_file: "/nonexistent".into(),
            pay: Some("0x00000000000000000000000000000000000e5c40".into()),
            treasury: "0x0101010101010101010101010101010101010101".into(),
            genesis: None,
        }],
        ens_rpc_file: None,
        price_sources: [
            crate::coins::PriceSource::kraken(),
            crate::coins::PriceSource::coingecko(),
        ],
        releaser_file: None,
    }
}
