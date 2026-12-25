//! The authenticator data a passkey signs over: the hash of the name it
//! was made for, flags, a signature counter, and at registration the new
//! credential's id and public key.

use super::cbor::Cbor;
use alloc::vec::Vec;
use sha2::{Digest, Sha256};

/// The flags byte's bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flag {
    /// The person touched the key.
    UserPresent,
    /// The key checked a PIN, a fingerprint or a face.
    UserVerified,
    /// A credential follows the counter.
    Attested,
}

impl Flag {
    fn bit(self) -> u8 {
        match self {
            Self::UserPresent => 0x01,
            Self::UserVerified => 0x04,
            Self::Attested => 0x40,
        }
    }
}

/// A new credential, as registration reports it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(cose))]
pub struct Attested {
    id: Vec<u8>,
    cose: Vec<u8>,
}

/// Parsed authenticator data.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(sign_count, attested), take(attested))]
pub struct AuthData {
    rp_hash: Vec<u8>,
    flags: u8,
    sign_count: u32,
    attested: Option<Attested>,
}

impl AuthData {
    /// Read `bytes`; nothing when they are short or malformed.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<AuthData> {
        let rp_hash = bytes.get(..32)?.to_vec();
        let flags = *bytes.get(32)?;
        let mut count = [0_u8; 4];
        count.copy_from_slice(bytes.get(33..37)?);
        let mut data = AuthData {
            rp_hash,
            flags,
            sign_count: u32::from_be_bytes(count),
            attested: None,
        };
        if data.has(Flag::Attested) {
            // 16 bytes of AAGUID, then the id's length and the id.
            let length = bytes.get(53..55)?;
            let length = usize::from(u16::from_be_bytes([length[0], length[1]]));
            let id = bytes.get(55..55 + length)?.to_vec();
            let rest = bytes.get(55 + length..)?;
            let (_, used) = Cbor::first(rest)?;
            data.attested = Some(Attested {
                id,
                cose: rest[..used].to_vec(),
            });
        }
        Some(data)
    }

    /// Whether `flag` is set.
    #[must_use]
    pub fn has(&self, flag: Flag) -> bool {
        self.flags & flag.bit() != 0
    }

    /// Whether it was made for the relying party `rp_id`.
    #[must_use]
    pub fn for_party(&self, rp_id: &str) -> bool {
        Sha256::digest(rp_id.as_bytes()).as_slice() == self.rp_hash.as_slice()
    }
}
