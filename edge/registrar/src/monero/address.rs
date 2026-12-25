//! A Monero address, read and checked.

use super::{Address, BLOCK_CHARS, INTEGRATED, PRIMARY, SUBADDRESS};

/// A Monero address, read and checked.
pub(crate) struct MoneroAddress;

impl MoneroAddress {
    /// Monero's base58: the bitcoin alphabet over 8-byte blocks, each written in
    /// 11 characters (the tail in fewer), so leading zero bytes keep their place.
    pub(super) fn base58_decode(text: &str) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(text.len() * 8 / 11 + 8);
        for chunk in text.as_bytes().chunks(11) {
            let size = BLOCK_CHARS.iter().position(|n| *n == chunk.len())?;
            let digits = std::str::from_utf8(chunk).ok()?;
            let mut value: u128 = 0;
            for c in digits.bytes() {
                let d = crate::solana::ALPHABET.iter().position(|a| *a == c)? as u128;
                value = value.checked_mul(58)?.checked_add(d)?;
            }
            if size < 8 && value >> (8 * size) != 0 {
                return None;
            }
            let value = u64::try_from(value).ok()?;
            out.extend_from_slice(&value.to_be_bytes()[8 - size..]);
        }
        Some(out)
    }

    /// The primary address in `text`, or why it is not one.
    pub(crate) fn parse_address(text: &str) -> Result<Address, &'static str> {
        let text = text.trim();
        let raw = (text.len() == 95)
            .then(|| Self::base58_decode(text))
            .flatten()
            .filter(|raw| raw.len() == 69)
            .ok_or("that is not a Monero address")?;
        if crate::stablecoin::keccak256(&raw[..65])[..4] != raw[65..] {
            return Err("that Monero address has a typo in it");
        }
        let prefix = raw[0];
        if SUBADDRESS.contains(&prefix) {
            return Err(
                "send the wallet's primary address, the one starting with 4, not a subaddress",
            );
        }
        if INTEGRATED.contains(&prefix) {
            return Err("send the wallet's primary address, not an integrated one");
        }
        let (_, net) = PRIMARY
            .iter()
            .find(|(p, _)| *p == prefix)
            .ok_or("that is not a Monero address")?;
        let mut spend = [0u8; 32];
        let mut view = [0u8; 32];
        spend.copy_from_slice(&raw[1..33]);
        view.copy_from_slice(&raw[33..65]);
        Ok(Address {
            net: *net,
            spend,
            view,
        })
    }
}
