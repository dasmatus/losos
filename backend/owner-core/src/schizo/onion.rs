//! Tor addresses.

use alloc::string::{String, ToString};

use serde_json::Value;

/// A v3 onion address: 56 base32 letters and `.onion`.
pub struct Onion;

impl Onion {
    #[must_use]
    pub fn is_valid(name: &str) -> bool {
        name.strip_suffix(".onion").is_some_and(|label| {
            label.len() == 56
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b))
        })
    }

    /// The box's own address in `addresses`, the document
    /// modules/hidden-lib.nix lists its names in.
    #[must_use]
    pub fn of_box(addresses: &[u8]) -> Option<String> {
        let doc: Value = serde_json::from_slice(addresses).ok()?;
        doc.pointer("/front/tor")
            .and_then(Value::as_str)
            .filter(|name| Onion::is_valid(name))
            .map(ToString::to_string)
    }
}
