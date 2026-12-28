//! Who a store add-on is granted to without naming it in an assistant's own
//! list: the assistant it was installed into, or every assistant.

use super::mcp::McpEntry;

/// A `granted` value that names no one assistant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Grant {
    /// Every assistant on the box, written `*`.
    EveryAssistant,
}

impl Grant {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EveryAssistant => "*",
        }
    }
}

impl McpEntry {
    /// How many assistants one entry grants by name.
    #[must_use]
    pub fn most_granted() -> u8 {
        16
    }

    /// Whether this entry is granted to the assistant `slug` by itself.
    #[must_use]
    pub fn grants(&self, slug: &str) -> bool {
        self.granted()
            .iter()
            .any(|named| named == Grant::EveryAssistant.as_str() || named == slug)
    }
}
