//! The door of backup storage bought on the mesh.

use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;
use sha2::{Digest, Sha256};

/// The backup door of one storage order, opened by the recovery code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Door<'a> {
    /// The storage order, `ord_<hex>`.
    order: &'a str,
}

impl Door<'_> {
    /// Whether `id` is the shape of a market order id: `ord_` and lowercase
    /// hex.
    #[must_use]
    pub fn is_order(id: &str) -> bool {
        id.strip_prefix("ord_").is_some_and(|hex| {
            !hex.is_empty()
                && hex.len() <= 48
                && hex
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
    }

    /// The door's password: SHA-256, in hex, of `losos-backup-door`, the
    /// order and the recovery code, a line each. `modules/backup.nix` makes
    /// the same one in the shell, so the code typed for a restore opens the
    /// door of the box that made the backup.
    #[must_use]
    pub fn secret(self, code: &str) -> String {
        Self::sha256_hex(&format!(
            "losos-backup-door\n{}\n{}",
            self.order,
            code.trim()
        ))
    }

    /// What the edge keeps of a door's password: its SHA-256 in hex.
    #[must_use]
    pub fn key(secret: &str) -> String {
        Self::sha256_hex(secret)
    }

    fn sha256_hex(text: &str) -> String {
        Sha256::digest(text.as_bytes())
            .iter()
            .fold(String::with_capacity(64), |mut out, byte| {
                let _ = write!(out, "{byte:02x}");
                out
            })
    }
}
