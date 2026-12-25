//! The session an HTTP MCP server names in a header, sent back with the
//! next message.

use alloc::string::{String, ToString};

/// The `Mcp-Session-Id` header.
pub struct SessionId;

impl SessionId {
    /// The header line for `id`; nothing for one that is no plain header
    /// value.
    #[must_use]
    pub fn header(id: &str) -> Option<String> {
        let usable = !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control);
        usable.then(|| ["Mcp-Session-Id: ", id].concat())
    }

    /// The id among an answer's header lines, if the server named one.
    #[must_use]
    pub fn read(headers: &str) -> Option<String> {
        headers.lines().find_map(|line| {
            let (name, value) = line.split_once(':')?;
            let value = value.trim();
            let named = name.trim().eq_ignore_ascii_case("mcp-session-id");
            (named && !value.is_empty()).then(|| value.to_string())
        })
    }
}

#[cfg(test)]
mod tests;
