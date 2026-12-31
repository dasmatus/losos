//! The address a PC's network card asks from.

use alloc::string::{String, ToString};
use core::fmt;

use serde::{Deserialize, Serialize};

/// A MAC address in the one spelling the edge keeps: `52:54:00:12:34:56`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Mac(String);

impl Mac {
    /// `text` as an address: six pairs of hex digits, set apart by colons or
    /// dashes.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let pairs: String = text
            .split([':', '-'])
            .map(|pair| {
                let whole = pair.len() == 2 && pair.bytes().all(|byte| byte.is_ascii_hexdigit());
                whole.then(|| pair.to_ascii_lowercase())
            })
            .collect::<Option<alloc::vec::Vec<String>>>()?
            .join(":");
        (pairs.len() == 17).then_some(Self(pairs))
    }
}

impl TryFrom<String> for Mac {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        Self::read(&text).ok_or_else(|| "not a MAC address".to_string())
    }
}

impl From<Mac> for String {
    fn from(mac: Mac) -> Self {
        mac.0
    }
}

impl fmt::Display for Mac {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests;
