//! The bounds on a registered MCP server and on what it may say.

/// A count, a length in characters, or a size in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpLimit {
    /// Entries one box carries.
    Entries,
    /// Characters of a display name or an owner.
    LabelChars,
    /// Characters of a command path.
    CommandChars,
    UrlChars,
    /// Literal arguments of a local server.
    Args,
    ArgChars,
    /// Bytes of one answer; a larger one is a broken server, not material
    /// for a turn.
    ResponseBytes,
    /// Bytes of one JSON-RPC line from a local server.
    LineBytes,
    /// Milliseconds one call waits.
    WaitMs,
    /// Characters of a tool's text that go back into the chat.
    ToolTextChars,
}

impl McpLimit {
    #[must_use]
    pub fn count(self) -> usize {
        match self {
            McpLimit::Entries | McpLimit::LabelChars => 64,
            McpLimit::CommandChars | McpLimit::ArgChars => 256,
            McpLimit::UrlChars => 512,
            McpLimit::Args => 16,
            McpLimit::ResponseBytes => 256 * 1024,
            McpLimit::LineBytes => 64 * 1024,
            McpLimit::WaitMs => 15_000,
            McpLimit::ToolTextChars => 8_000,
        }
    }
}
