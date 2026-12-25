//! The server-sent events a watching browser reads.

use super::{WatchEvent, WatchSnapshot};
use alloc::format;
use alloc::string::String;
use serde::Serialize;

/// One server-sent event, as text.
pub struct Frame;

impl Frame {
    /// The first event of a stream: the whole state. None when it cannot be
    /// written as JSON.
    #[must_use]
    pub fn opening(snapshot: &WatchSnapshot) -> Option<String> {
        Self::json("snapshot", snapshot)
    }

    /// A change, under the name of its kind.
    #[must_use]
    pub fn change(event: &WatchEvent) -> Option<String> {
        match event {
            WatchEvent::Status(snapshot) => Self::json("status", snapshot),
            WatchEvent::Log(entry) => Self::json("log", entry),
            WatchEvent::Measure(measure) => Self::json("measure", measure),
        }
    }

    /// A comment that keeps a quiet stream open.
    #[must_use]
    pub fn keepalive() -> &'static str {
        ": keepalive\n\n"
    }

    fn json<Data: Serialize>(event: &str, data: &Data) -> Option<String> {
        let json = serde_json::to_string(data).ok()?;
        Some(format!("event: {event}\ndata: {json}\n\n"))
    }
}

#[cfg(test)]
mod tests;
