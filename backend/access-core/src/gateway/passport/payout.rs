//! Where a share of the market fee is paid.

use alloc::string::{String, ToString};

/// A payout address on a network.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Payout<'a> {
    network: &'a str,
    address: &'a str,
}

impl Payout<'_> {
    /// A network name: lower-case letters, digits and dashes.
    #[must_use]
    pub fn network_ok(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 32
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    fn is_solana(&self) -> bool {
        self.network.starts_with("solana")
    }

    /// Whether the address has the shape its network uses: `0x` and 40 hex
    /// digits on an EVM network, 32 to 44 base58 characters on Solana.
    #[must_use]
    pub fn address_ok(&self) -> bool {
        let address = self.address;
        if self.is_solana() {
            (32..=44).contains(&address.len())
                && address
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() && !matches!(b, b'0' | b'O' | b'I' | b'l'))
        } else {
            address.len() == 42
                && address.starts_with("0x")
                && address[2..].bytes().all(|b| b.is_ascii_hexdigit())
        }
    }

    /// The address as compared: EVM hex in lower case, Solana as written.
    #[must_use]
    pub fn normalized(&self) -> String {
        if self.is_solana() {
            self.address.to_string()
        } else {
            self.address.to_ascii_lowercase()
        }
    }
}
