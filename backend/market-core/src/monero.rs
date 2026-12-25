//! The box's check of a Monero key pair before it goes to the edge: the
//! private key the owner pasted must be the view key of the address, never
//! its spend key. The edge checks the same and more (the checksum, the
//! network); this half exists so a spend key pasted by mistake never leaves
//! the box.

use alloc::vec::Vec;

use curve25519_dalek::{EdwardsPoint, Scalar};

use crate::escrow::Base58;

/// The checks of a pasted Monero view key.
pub(crate) struct MoneroKey;

impl MoneroKey {
    /// Characters each tail length of Monero's 8-byte base58 blocks takes.
    fn block_chars() -> [usize; 9] {
        [0, 2, 3, 5, 6, 7, 9, 10, 11]
    }

    /// Monero's base58: 8-byte blocks of 11 characters, the tail in fewer.
    fn base58_decode(text: &str) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(text.len() * 8 / 11 + 8);
        for chunk in text.as_bytes().chunks(11) {
            let size = Self::block_chars().iter().position(|n| *n == chunk.len())?;
            let mut value: u128 = 0;
            for c in chunk {
                let d = u128::from(Base58::digit(*c)?);
                value = value.checked_mul(58)?.checked_add(d)?;
            }
            if value >> (8 * size) != 0 {
                return None;
            }
            out.extend_from_slice(&u64::try_from(value).ok()?.to_be_bytes()[8 - size..]);
        }
        Some(out)
    }

    /// The public spend and view keys of a 95-character address.
    fn public_keys(address: &str) -> Option<([u8; 32], [u8; 32])> {
        if address.len() != 95 {
            return None;
        }
        let raw = Self::base58_decode(address)?;
        if raw.len() != 69 {
            return None;
        }
        let mut spend = [0u8; 32];
        let mut view = [0u8; 32];
        spend.copy_from_slice(&raw[1..33]);
        view.copy_from_slice(&raw[33..65]);
        Some((spend, view))
    }

    fn hex32(text: &str) -> Option<[u8; 32]> {
        if text.len() != 64 {
            return None;
        }
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()?;
        }
        Some(out)
    }

    /// Why `view_key` is not the private view key of `address`, if it is not.
    pub(crate) fn check(address: &str, view_key: &str) -> Result<(), &'static str> {
        let (spend, view) = Self::public_keys(address).ok_or("That is not a Monero address")?;
        let scalar = Self::hex32(view_key)
            .and_then(|b| Option::<Scalar>::from(Scalar::from_canonical_bytes(b)))
            .ok_or("That is not a Monero private view key")?;
        let public = EdwardsPoint::mul_base(&scalar).compress().to_bytes();
        if public == spend {
            return Err(
                "That is the spend key, which stays in your wallet. Paste the private view key",
            );
        }
        if public != view {
            return Err("That view key does not belong to this address");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
