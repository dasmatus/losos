use alloc::string::{String, ToString};
use core::fmt;

use crate::error::{Error, Result};

/// A content address: the BLAKE3 hash of the object's encoded bytes.
/// Hashing the encoding (tag included) is git's trick: two objects of
/// different kinds can never collide by construction, chunk bytes that
/// happen to look like a blob header included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, losos_fields::Fields)]
#[fields(names(bytes), copy, new)]
pub struct ObjectId([u8; 32]);

impl ObjectId {
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }

    /// Start an incremental hash (see [`IdHasher`]).
    #[must_use]
    pub fn hasher() -> IdHasher {
        IdHasher(blake3::Hasher::new())
    }
    #[must_use]
    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(64);
        for b in self.0 {
            s.push((b >> 4).hex_digit());
            s.push((b & 0xf).hex_digit());
        }
        s
    }

    /// The first 12 hex characters, the way `git log` abbreviates.
    #[must_use]
    pub fn short(&self) -> String {
        self.to_hex()[..12].to_string()
    }

    /// Parses a hex object id.
    /// # Errors
    /// Fails on text that is not a hex object id.
    pub fn from_hex(text: &str) -> Result<Self> {
        let text = text.trim();
        if text.len() != 64 {
            return Err(Error::Corrupt("object id is not 64 hex characters"));
        }
        Self::from_hex_bytes(text.bytes())
    }

    /// An id from exactly 64 hex digits, two per byte.
    fn from_hex_bytes(mut digits: impl Iterator<Item = u8>) -> Result<Self> {
        let mut bytes = [0u8; 32];
        for out in &mut bytes {
            let mut nibble = || {
                digits
                    .next()
                    .map_or(Err(Error::Corrupt("short id")), u8::hex_value)
            };
            *out = (nibble()? << 4) | nibble()?;
        }
        Ok(Self(bytes))
    }

    /// Parse an id from two hex slices (a store fanout dir name and
    /// a file name) without allocating: the scans that enumerate a
    /// whole object store do this per object.
    /// # Errors
    /// Fails on text that is not a hex object id.
    pub fn from_hex_parts(dir: &[u8], name: &[u8]) -> Result<Self> {
        if dir.len() + name.len() != 64 {
            return Err(Error::Corrupt("object id is not 64 hex characters"));
        }
        Self::from_hex_bytes(dir.iter().chain(name).copied())
    }

    /// The id a gitlink entry carries for a foreign commit: its
    /// SHA-1 in the first 20 bytes, zero-padded. Deterministic and
    /// reversible ([`ObjectId::as_gitlink`]), which is all a
    /// submodule reference in a tree needs to survive a round trip
    /// through git export.
    #[must_use]
    pub fn gitlink_id(sha1: &[u8; 20]) -> Self {
        let mut bytes = [0u8; 32];
        bytes[..20].copy_from_slice(sha1);
        Self(bytes)
    }

    #[must_use]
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
    #[must_use]
    pub fn starts_with_hex(&self, prefix: &str) -> bool {
        let prefix = prefix.trim();
        if prefix.is_empty() || prefix.len() > 64 {
            return false;
        }
        // Compare nibble by nibble: no allocation, and the common
        // case here is scanning every object id in a store.
        for (i, pc) in prefix.bytes().enumerate() {
            let Ok(want) = pc.hex_value() else {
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

/// One hex digit, either way.
pub trait Hex {
    /// The value of this ASCII hex digit.
    /// # Errors
    /// Fails on a byte that is not a hex digit.
    fn hex_value(self) -> Result<u8>;
    /// This nibble (0 to 15) as a lowercase hex digit.
    fn hex_digit(self) -> char;
}

impl Hex for u8 {
    fn hex_value(self) -> Result<u8> {
        match self {
            b'0'..=b'9' => Ok(self - b'0'),
            b'a'..=b'f' => Ok(self - b'a' + 10),
            b'A'..=b'F' => Ok(self - b'A' + 10),
            _ => Err(Error::Corrupt("object id is not 64 hex characters")),
        }
    }

    fn hex_digit(self) -> char {
        char::from(if self < 10 {
            b'0' + self
        } else {
            b'a' + self - 10
        })
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// Incremental BLAKE3 for streams: feed buffered slices from any
/// reader (std or otherwise), finalize to an `ObjectId`. This is
/// the streaming counterpart of [`ObjectId::from_bytes`].
pub struct IdHasher(blake3::Hasher);

impl IdHasher {
    pub fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    #[must_use]
    pub fn finalize(self) -> ObjectId {
        ObjectId(*self.0.finalize().as_bytes())
    }
}
