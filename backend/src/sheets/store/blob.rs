//! A BLOB in a workbook, as the text the grid shows.

use std::fmt::Write as _;

#[cfg(test)]
mod tests;

/// A BLOB as text, one string however long it is.
pub(super) struct BlobText;

impl BlobText {
    /// The BLOB as SQL writes it, `X'0AFF'`.
    pub(super) fn literal(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2 + 3);
        out.push_str("X'");
        for byte in bytes {
            let _ = write!(out, "{byte:02X}");
        }
        out.push('\'');
        out
    }
}
