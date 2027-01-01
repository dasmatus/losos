//! When something happened, as LosOS Repos writes it.

use alloc::borrow::ToOwned;
use alloc::string::String;
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Deserializer};

/// Every site has its own way of writing a time: with fractions of a
/// second, or in its own zone. Here they are all UTC, to the second.
pub struct Moment;

impl Moment {
    /// `text` in UTC, or unchanged when it is no time.
    #[must_use]
    pub fn utc(text: &str) -> String {
        DateTime::parse_from_rfc3339(text).map_or_else(
            |_| text.to_owned(),
            |when| {
                when.with_timezone(&Utc)
                    .to_rfc3339_opts(SecondsFormat::Secs, true)
            },
        )
    }

    /// # Errors
    /// When the field holds no text.
    pub fn read<'de, D: Deserializer<'de>>(from: D) -> Result<String, D::Error> {
        Ok(Self::utc(&String::deserialize(from)?))
    }

    /// # Errors
    /// When the field holds neither text nor null.
    pub fn read_any<'de, D: Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
        let text = Option::<String>::deserialize(from)?;
        Ok(text.as_deref().map(Self::utc))
    }
}

#[cfg(test)]
mod tests;
