//! A BLOB in a workbook, as the text the grid shows.

use alloc::string::String;
use core::fmt::Write as _;

/// A BLOB as text, one string however long it is.
pub struct BlobText;

impl BlobText {
    /// The BLOB as SQL writes it, `X'0AFF'`.
    #[must_use]
    pub fn literal(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2 + 3);
        out.push_str("X'");
        for byte in bytes {
            let _ = write!(out, "{byte:02X}");
        }
        out.push('\'');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::BlobText;

    #[test]
    fn bytes_are_two_digits_each() {
        assert_eq!(BlobText::literal(&[]), "X''");
        assert_eq!(BlobText::literal(&[0x00, 0xff]), "X'00FF'");
    }
}
