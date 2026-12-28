//! Git object names, kept as their 20 bytes.

use std::fmt;
use std::io::Write;

use crate::error::{Area, Result};

use super::catfile::Kind;

/// A git SHA-1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, losos_fields::Fields)]
#[fields(names(value), copy, edit, new)]
pub(super) struct GitSha([u8; 20]);

/// A SHA-1 as 40 hex digits, on the stack.
pub(super) struct GitHex([u8; 40]);

impl GitSha {
    /// Read 40 hex digits.
    pub(super) fn parse(text: &str) -> Result<GitSha> {
        let bad = || Area::Mirror.fail(format!("not a SHA-1: {text}"));
        let bytes = text.as_bytes();
        if bytes.len() != 40 {
            return Err(bad());
        }
        let mut out = [0u8; 20];
        for (o, pair) in out.iter_mut().zip(bytes.as_chunks::<2>().0) {
            let pair = std::str::from_utf8(pair.as_slice()).map_err(|_| bad())?;
            *o = u8::from_str_radix(pair, 16).map_err(|_| bad())?;
        }
        Ok(GitSha(out))
    }

    /// The name git gives an object of `kind` holding `data`.
    pub(super) fn of(kind: Kind, data: &[u8]) -> GitSha {
        let mut header = [0u8; 32];
        let free = {
            let mut cursor = &mut header[..];
            // A kind name, a space, at most 20 digits and a NUL fit.
            let _ = write!(cursor, "{} {}\0", kind.name(), data.len());
            cursor.len()
        };
        let mut h = sha1_smol::Sha1::new();
        h.update(&header[..header.len() - free]);
        h.update(data);
        GitSha(h.digest().bytes())
    }

    pub(super) fn hex(self) -> GitHex {
        let digits = b"0123456789abcdef";
        let mut out = [0u8; 40];
        for (pair, b) in out.as_chunks_mut::<2>().0.iter_mut().zip(self.0) {
            pair[0] = digits[usize::from(b >> 4)];
            pair[1] = digits[usize::from(b & 0x0f)];
        }
        GitHex(out)
    }
}

impl GitHex {
    pub(super) fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl fmt::Display for GitSha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.hex().as_str())
    }
}
