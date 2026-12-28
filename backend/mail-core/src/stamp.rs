//! What makes one message unlike any other.

use alloc::{format, string::String};
use core::fmt::Write as _;

/// A message's date, its id and the boundary between its parts. The clock
/// and the random bytes are the caller's.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub struct Stamp {
    boundary: String,
    /// `<...@domain>`.
    message_id: String,
    /// RFC 5322 date, e.g. `Thu, 22 Oct 2026 10:00:00 +0000`.
    date: String,
}

impl Stamp {
    /// For a message sent on `date` from `domain`, with sixteen random
    /// bytes each for the boundary and the id.
    #[must_use]
    pub fn new(boundary: [u8; 16], id: [u8; 16], domain: &str, date: String) -> Stamp {
        Stamp {
            boundary: format!("losos-{}", Self::hex(&boundary)),
            message_id: format!("<{}@{domain}>", Self::hex(&id)),
            date,
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
    }
}
