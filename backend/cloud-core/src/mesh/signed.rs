//! The bytes a box signs.

use alloc::vec::Vec;

/// What is signed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signed;

impl Signed {
    /// The mesh's own context, so a signature made for it cannot be
    /// replayed as anything else, then each part with its length in front,
    /// so no two different lists of parts sign the same bytes.
    #[must_use]
    pub fn message(parts: &[&[u8]]) -> Vec<u8> {
        let mut out = b"losos-mesh-v1".to_vec();
        for part in parts {
            out.extend_from_slice(&u32::try_from(part.len()).unwrap_or(u32::MAX).to_be_bytes());
            out.extend_from_slice(part);
        }
        out
    }
}

/// What both sides of a handshake sign: both nonces and both names, so
/// neither signature can be replayed on another connection or toward
/// another box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Proof<'a> {
    client_nonce: &'a str,
    server_nonce: &'a str,
    /// The dialler's name.
    client: &'a str,
    /// The answerer's name.
    server: &'a str,
}

impl<'a> Proof<'a> {
    fn parts(&self, side: &'a [u8]) -> [&'a [u8]; 5] {
        [
            side,
            self.client_nonce.as_bytes(),
            self.server_nonce.as_bytes(),
            self.client.as_bytes(),
            self.server.as_bytes(),
        ]
    }

    /// The parts the answerer signs.
    #[must_use]
    pub fn by_server(&self) -> [&'a [u8]; 5] {
        self.parts(b"server")
    }

    /// The parts the dialler signs.
    #[must_use]
    pub fn by_client(&self) -> [&'a [u8]; 5] {
        self.parts(b"client")
    }
}
