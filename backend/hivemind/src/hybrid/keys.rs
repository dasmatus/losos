//! The hybrid keys and signatures as boxes send and keep them: plain bytes,
//! so a crate that only carries them builds without aws-lc-rs.

use alloc::vec::Vec;

/// What other boxes pin for this box.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct SignPublic {
    ecdsa: Vec<u8>,
    mldsa: Vec<u8>,
}

/// One signature of each kind over the same message.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(mldsa), take(mldsa), new)]
pub struct HybridSignature {
    ecdsa: Vec<u8>,
    mldsa: Vec<u8>,
}

/// The public half another box encapsulates to.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct KemPublic {
    ecdh: Vec<u8>,
    mlkem: Vec<u8>,
}

/// What travels to the holder of the secret half.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit(mlkem), new)]
pub struct KemCiphertext {
    ecdh: Vec<u8>,
    mlkem: Vec<u8>,
}
