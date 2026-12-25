//! Autocrypt, Level 1: keys in the headers of ordinary mail.

use alloc::{format, string::String, vec::Vec};

use base64::{engine::general_purpose::STANDARD, Engine as _};

use crate::Address;

/// An `Autocrypt:` header that Level 1 may use.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, parts)]
pub struct Autocrypt {
    /// Whose key it is, lower case.
    addr: String,
    /// The key, binary.
    key: Vec<u8>,
}

impl Autocrypt {
    /// The header's value for a message from `addr`, folded so no line
    /// passes 78 characters: `keydata` is base64, which ignores the folding
    /// whitespace.
    #[must_use]
    pub fn header(addr: &str, key: &[u8]) -> String {
        let data = STANDARD.encode(key);
        let mut out = format!(" addr={addr}; prefer-encrypt=mutual; keydata=");
        for chunk in data.as_bytes().chunks(72) {
            out.push_str("\r\n ");
            out.push_str(core::str::from_utf8(chunk).unwrap_or(""));
        }
        out
    }

    /// `None` when the header is not one Level 1 may use: no `addr` or
    /// `keydata`, or an attribute it does not know that does not start with
    /// `_`.
    #[must_use]
    pub fn parse(value: &str) -> Option<Autocrypt> {
        let mut addr = None;
        let mut keydata = None;
        for part in value.split(';') {
            let (k, v) = part.split_once('=')?;
            let (k, v) = (k.trim(), v.trim());
            match k {
                "addr" => addr = Some(v.to_ascii_lowercase()),
                "keydata" => keydata = Some(v),
                "prefer-encrypt" => {}
                other if other.starts_with('_') => {}
                _ => return None,
            }
        }
        let clean: String = keydata?.chars().filter(|c| !c.is_whitespace()).collect();
        let key = STANDARD.decode(clean.as_bytes()).ok()?;
        let addr = addr?;
        Address::valid(&addr).then_some(Autocrypt { addr, key })
    }

    /// The header of mail from `from`, when it teaches a key: it must be
    /// the sender's own address, and mail from the person themselves
    /// teaches nothing.
    #[must_use]
    pub fn taught(value: &str, from: &str, own_address: &str) -> Option<Autocrypt> {
        Self::parse(value).filter(|header| {
            header.addr == from.to_ascii_lowercase()
                && header.addr != own_address.to_ascii_lowercase()
        })
    }
}
