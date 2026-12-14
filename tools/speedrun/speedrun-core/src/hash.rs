use alloc::string::{String, ToString};
use core::fmt;

use crate::error::{Error, Result};

/// A content address: the BLAKE3 hash of the object's encoded bytes.
/// Hashing the encoding (tag included) is git's trick: two objects of
/// different kinds can never collide by construction, chunk bytes that
/// happen to look like a blob header included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId(pub [u8; 32]);

impl ObjectId {
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }

    /// Start an incremental hash (see [`IdHasher`]).
    pub fn hasher() -> IdHasher {
        IdHasher(blake3::Hasher::new())
    }
    pub fn to_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut s = String::with_capacity(64);
        for b in self.0 {
            s.push(HEX[(b >> 4) as usize] as char);
            s.push(HEX[(b & 0xf) as usize] as char);
        }
        s
    }

    /// The first 12 hex characters, the way `git log` abbreviates.
    pub fn short(&self) -> String {
        self.to_hex()[..12].to_string()
    }

    pub fn from_hex(text: &str) -> Result<Self> {
        let text = text.trim();
        if text.len() != 64 {
            return Err(Error::Corrupt("object id is not 64 hex characters"));
        }
        let mut bytes = [0u8; 32];
        let raw = text.as_bytes();
        for (i, out) in bytes.iter_mut().enumerate() {
            let hi = hex_val(raw[2 * i])?;
            let lo = hex_val(raw[2 * i + 1])?;
            *out = (hi << 4) | lo;
        }
        Ok(Self(bytes))
    }

    /// Parse an id from two hex slices (a store fanout dir name and
    /// a file name) without allocating: the scans that enumerate a
    /// whole object store do this per object.
    pub fn from_hex_parts(dir: &[u8], name: &[u8]) -> Result<Self> {
        if dir.len() + name.len() != 64 {
            return Err(Error::Corrupt("object id is not 64 hex characters"));
        }
        let mut bytes = [0u8; 32];
        for i in 0..32 {
            let hi = if i < dir.len() / 2 {
                hex_val(dir[2 * i])?
            } else {
                hex_val(name[2 * (i - dir.len() / 2)])?
            };
            let lo = if i < dir.len() / 2 {
                hex_val(dir[2 * i + 1])?
            } else {
                hex_val(name[2 * (i - dir.len() / 2) + 1])?
            };
            bytes[i] = (hi << 4) | lo;
        }
        Ok(Self(bytes))
    }

    /// The id a gitlink entry carries for a foreign commit: its
    /// SHA-1 in the first 20 bytes, zero-padded. Deterministic and
    /// reversible ([`ObjectId::as_gitlink`]), which is all a
    /// submodule reference in a tree needs to survive a round trip
    /// through git export.
    pub fn gitlink_id(sha1: &[u8; 20]) -> Self {
        let mut bytes = [0u8; 32];
        bytes[..20].copy_from_slice(sha1);
        Self(bytes)
    }

    pub fn as_gitlink(&self) -> Option<[u8; 20]> {
        if self.0[20..].iter().all(|b| *b == 0) {
            let mut sha = [0u8; 20];
            sha.copy_from_slice(&self.0[..20]);
            Some(sha)
        } else {
            None
        }
    }

    /// True when `prefix` (hex) names this id. Used by commands that
    /// accept the abbreviated ids `log` prints.
    pub fn starts_with_hex(&self, prefix: &str) -> bool {
        let prefix = prefix.trim();
        if prefix.is_empty() || prefix.len() > 64 {
            return false;
        }
        // Compare nibble by nibble: no allocation, and the common
        // case here is scanning every object id in a store.
        for (i, pc) in prefix.bytes().enumerate() {
            let Some(want) = hex_val(pc).ok() else {
                return false;
            };
            let byte = self.0[i / 2];
            let got = if i % 2 == 0 { byte >> 4 } else { byte & 0xf };
            if got != want {
                return false;
            }
        }
        true
    }
}

fn hex_val(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::Corrupt("object id is not 64 hex characters")),
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// Incremental BLAKE3 for streams: feed buffered slices from any
/// reader (std or otherwise), finalize to an ObjectId. This is
/// the streaming counterpart of [`ObjectId::from_bytes`].
pub struct IdHasher(blake3::Hasher);

impl IdHasher {
    pub fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    pub fn finalize(self) -> ObjectId {
        ObjectId(*self.0.finalize().as_bytes())
    }
}
