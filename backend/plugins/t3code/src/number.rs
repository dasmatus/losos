//! Which copy.

use alloc::{format, string::String};
use core::fmt;
use serde::{Serialize, Serializer};
use serde_json::Value;

/// A copy's number, from 1 to 16. Every name given to Docker is made from
/// one, so no other text reaches a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Number(u8);

impl Number {
    /// `losos.t3code.machines` stops at 16 (`modules/options-t3code.nix`).
    #[must_use]
    pub fn new(number: u64) -> Option<Self> {
        let number = u8::try_from(number).ok()?;
        (1..=16).contains(&number).then_some(Self(number))
    }

    /// A number as Docker's labels and the module write it, `3` and not `03`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let number = Self::new(text.parse().ok()?)?;
        (format!("{number}") == text).then_some(number)
    }

    /// The one in `{"number": 3}`.
    #[must_use]
    pub fn from_body(body: &Value) -> Option<Self> {
        Self::new(body["number"].as_u64()?)
    }

    /// The one a container or a volume is labelled with.
    #[must_use]
    pub fn labelled(seen: &Value) -> Option<Self> {
        Self::parse(seen["Labels"]["losos.t3code"].as_str()?)
    }

    /// The one a volume in `GET /volumes` is the disk of.
    #[must_use]
    pub fn of_volume(seen: &Value) -> Option<Self> {
        let number = Self::labelled(seen)?;
        (seen["Name"].as_str() == Some(number.name().as_str())).then_some(number)
    }

    /// Every copy up to this one.
    pub fn up_to(self) -> impl Iterator<Item = Self> {
        (1..=self.0).map(Self)
    }

    /// What its container and its volume are both called.
    #[must_use]
    pub fn name(self) -> String {
        format!("t3code-{self}")
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Serialize for Number {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.0)
    }
}

#[cfg(test)]
#[path = "number_tests.rs"]
mod tests;
