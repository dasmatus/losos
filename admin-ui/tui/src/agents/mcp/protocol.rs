//! The versions of the Model Context Protocol `losos mcp` speaks.

/// The versions of the protocol this server speaks, newest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    V20251125,
    V20250618,
    V20250326,
    V20241105,
}

impl Protocol {
    /// Every version, newest first.
    #[must_use]
    pub fn all() -> [Protocol; 4] {
        [
            Protocol::V20251125,
            Protocol::V20250618,
            Protocol::V20250326,
            Protocol::V20241105,
        ]
    }

    /// Its name on the wire.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Protocol::V20251125 => "2025-11-25",
            Protocol::V20250618 => "2025-06-18",
            Protocol::V20250326 => "2025-03-26",
            Protocol::V20241105 => "2024-11-05",
        }
    }
}
