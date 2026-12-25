//! `Authorization: Basic …`, as a file manager sends it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A name and a password as they were sent.
#[derive(Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, parts)]
pub struct Basic {
    name: String,
    password: String,
}

impl Basic {
    /// Name and password out of the header, when it is Basic auth and has
    /// both. Whether the name is one LosOS Login could have is the caller's
    /// to check.
    #[must_use]
    pub fn read(header: &str) -> Option<Self> {
        let (scheme, encoded) = header.trim().split_once(' ')?;
        if !scheme.eq_ignore_ascii_case("basic") {
            return None;
        }
        let decoded = String::from_utf8(Self::decode(encoded.trim())?).ok()?;
        let (name, password) = decoded.split_once(':')?;
        (!password.is_empty()).then(|| Basic {
            name: name.to_string(),
            password: password.to_string(),
        })
    }

    /// Whether the password has the shape of one LosOS Cloud made: 72
    /// letters and digits from a login flow, or five dash-joined groups of
    /// five from its security settings. A LosOS password of either shape is
    /// still taken by LosOS Cloud if its owner made it an app password.
    #[must_use]
    pub fn is_app_password(password: &str) -> bool {
        let flow = password.len() == 72 && password.bytes().all(|b| b.is_ascii_alphanumeric());
        let typed = password.split('-').count() == 5
            && password
                .split('-')
                .all(|group| group.len() == 5 && group.bytes().all(|b| b.is_ascii_alphanumeric()));
        flow || typed
    }

    fn digit(letter: u8) -> Option<u32> {
        Some(u32::from(match letter {
            b'A'..=b'Z' => letter - b'A',
            b'a'..=b'z' => letter - b'a' + 26,
            b'0'..=b'9' => letter - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        }))
    }

    /// Standard base64 with padding, as Basic auth uses.
    #[must_use]
    pub fn decode(text: &str) -> Option<Vec<u8>> {
        let bytes = text.as_bytes();
        if !bytes.len().is_multiple_of(4) {
            return None;
        }
        let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
        for (i, chunk) in bytes.chunks(4).enumerate() {
            let last = i == bytes.len() / 4 - 1;
            let pad = chunk.iter().rev().take_while(|b| **b == b'=').count();
            if pad > 2 || (pad > 0 && !last) {
                return None;
            }
            let mut bits = 0u32;
            for &letter in &chunk[..4 - pad] {
                bits = (bits << 6) | Self::digit(letter)?;
            }
            bits <<= [0, 6, 12][pad];
            out.extend_from_slice(&bits.to_be_bytes()[1..4 - pad]);
        }
        Some(out)
    }
}
