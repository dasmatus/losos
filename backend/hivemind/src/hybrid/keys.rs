//! The hybrid keys and signatures as boxes send and keep them: plain bytes,
//! so a crate that only carries them builds without aws-lc-rs.

use alloc::vec::Vec;

/// What other boxes pin for this box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignPublic {
    pub ecdsa: Vec<u8>,
    pub mldsa: Vec<u8>,
}

/// One signature of each kind over the same message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HybridSignature {
    pub ecdsa: Vec<u8>,
    pub mldsa: Vec<u8>,
}

/// The public half another box encapsulates to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KemPublic {
    pub ecdh: Vec<u8>,
    pub mlkem: Vec<u8>,
}

/// What travels to the holder of the secret half.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KemCiphertext {
    pub ecdh: Vec<u8>,
    pub mlkem: Vec<u8>,
}
