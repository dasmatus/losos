//! How much of each thing the box keeps.

use serde_json::{json, Value};

/// The most of one thing. Bytes are counted as JSON, but for the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Limit {
    /// Apps a box keeps.
    Apps = 24,
    /// Characters in an app's name.
    NameChars = 60,
    /// Characters in a summary.
    SummaryChars = 600,
    /// Bytes in a source.
    SourceBytes = 64 * 1024,
    /// Bytes in the whole data document of one app.
    DataBytes = 2 * 1024 * 1024,
    /// Bytes in a single object or value.
    ItemBytes = 32 * 1024,
    /// Collections and values one app may name, each.
    Names = 32,
    /// Characters in a collection's or value's name.
    KeyChars = 40,
}

impl Limit {
    #[must_use]
    pub fn size(self) -> usize {
        self as usize
    }

    /// The limits the apps' page shows.
    #[must_use]
    pub fn shown() -> Value {
        json!({
            "apps": Limit::Apps.size(),
            "nameChars": Limit::NameChars.size(),
            "sourceBytes": Limit::SourceBytes.size(),
            "dataBytes": Limit::DataBytes.size(),
        })
    }
}
