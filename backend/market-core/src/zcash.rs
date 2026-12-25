//! The box's check of a Zcash key before it goes to the edge: a unified
//! viewing key, full (`uview…`) or incoming (`uivk…`), never a spending key
//! or a seed phrase. Zcash gives its secrets prefixes of their own, so the
//! shape tells them apart here, and one pasted by mistake never leaves the
//! box. The edge decodes the key and checks its checksum and network.

use alloc::vec::Vec;

/// The checks of a pasted Zcash key.
pub(crate) struct ZcashKey;

impl ZcashKey {
    /// What follows the human-readable part of a unified viewing key on
    /// mainnet, testnet or regtest, with bech32m's separator.
    fn viewing_data(key: &str) -> Option<&str> {
        [
            "uview1",
            "uviewtest1",
            "uviewregtest1",
            "uivk1",
            "uivktest1",
            "uivkregtest1",
        ]
        .iter()
        .find_map(|prefix| key.strip_prefix(prefix))
    }

    /// Whether this is an encoded spending key: Orchard's and Sapling's, on
    /// every network.
    fn is_secret(lower: &str) -> bool {
        lower.starts_with("secret-") || lower.starts_with("zxsk")
    }

    fn spending() -> &'static str {
        "that is a spending key; never send it to anyone. Send the unified viewing key (uview… or uivk…)"
    }

    fn seed() -> &'static str {
        "that looks like a seed phrase; never send it to anyone. Send the unified viewing key (uview… or uivk…)"
    }

    /// Why `key` is not a unified viewing key the box should send, if it is not.
    pub(crate) fn check(key: &str) -> Result<(), &'static str> {
        let key = key.trim();
        let lower = key.to_ascii_lowercase();
        if Self::is_secret(&lower) {
            return Err(Self::spending());
        }
        let words: Vec<&str> = key.split_whitespace().collect();
        if words.len() >= 12
            && words
                .iter()
                .all(|w| w.chars().all(|c| c.is_ascii_lowercase()))
        {
            return Err(Self::seed());
        }
        if lower.starts_with("zxview") {
            return Err("that is a Sapling viewing key; send the unified viewing key (uview…)");
        }
        let Some(data) = Self::viewing_data(key) else {
            return Err("key is not a Zcash unified viewing key (uview… or uivk…)");
        };
        if key.len() > 2_000
            || data.len() < 6
            || !data
                .chars()
                .all(|c| "qpzry9x8gf2tvdw0s3jn54khce6mua7l".contains(c))
        {
            return Err("key is not a Zcash unified viewing key (uview… or uivk…)");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
