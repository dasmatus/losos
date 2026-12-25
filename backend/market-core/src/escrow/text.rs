//! Hex and base58, the two ways keys and signatures are written.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write as _;

/// Lowercase hex.
pub(crate) struct Hex;

impl Hex {
    pub(crate) fn encode(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
    }

    /// The bytes of a hex text, with or without `0x`.
    pub(crate) fn decode(raw: &str) -> Option<Vec<u8>> {
        let raw = raw.strip_prefix("0x").unwrap_or(raw);
        if !raw.len().is_multiple_of(2) || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        (0..raw.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&raw[i..i + 2], 16).ok())
            .collect()
    }
}

/// Base58 with Bitcoin's alphabet, which Solana and Monero use too.
pub(crate) struct Base58;

impl Base58 {
    pub(crate) fn alphabet() -> &'static [u8; 58] {
        b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    }

    /// What one character stands for.
    pub(crate) fn digit(character: u8) -> Option<u8> {
        let place = Self::alphabet().iter().position(|a| *a == character)?;
        u8::try_from(place).ok()
    }

    pub(crate) fn encode(bytes: &[u8]) -> String {
        let zeros = bytes.iter().take_while(|b| **b == 0).count();
        let mut digits: Vec<u8> = Vec::new();
        for b in bytes {
            let mut carry = u32::from(*b);
            for d in &mut digits {
                carry += u32::from(*d) << 8;
                *d = (carry % 58) as u8;
                carry /= 58;
            }
            while carry > 0 {
                digits.push((carry % 58) as u8);
                carry /= 58;
            }
        }
        let mut out = "1".repeat(zeros);
        out.extend(
            digits
                .iter()
                .rev()
                .map(|d| Self::alphabet()[*d as usize] as char),
        );
        out
    }

    /// A 32-byte key or account, from base58.
    pub(crate) fn key(raw: &str) -> Option<[u8; 32]> {
        if raw.is_empty() || raw.len() > 44 {
            return None;
        }
        let zeros = raw.bytes().take_while(|b| *b == b'1').count();
        let mut bytes: Vec<u8> = Vec::new();
        for c in raw.bytes().skip(zeros) {
            let mut carry = u32::from(Self::digit(c)?);
            for b in &mut bytes {
                carry += u32::from(*b) * 58;
                *b = (carry & 0xff) as u8;
                carry >>= 8;
            }
            while carry > 0 {
                bytes.push((carry & 0xff) as u8);
                carry >>= 8;
            }
        }
        let mut out = vec![0u8; zeros];
        out.extend(bytes.iter().rev());
        out.try_into().ok()
    }
}
