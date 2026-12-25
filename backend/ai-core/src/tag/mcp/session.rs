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
mod tests {
    use super::*;

    #[test]
    fn a_session_is_read_and_sent_back_on_one_line() {
        let headers = "HTTP/1.1 200 OK\r\nContent-Type: x\r\nmcp-session-id: s3ss10n\r\n\r\n";
        let id = SessionId::read(headers).unwrap();
        assert_eq!(
            SessionId::header(&id).as_deref(),
            Some("Mcp-Session-Id: s3ss10n")
        );
        assert_eq!(SessionId::read("Mcp-Session-Id:  \r\n"), None);
        for bad in ["", "a\r\nX-Other: b", &"x".repeat(257)] {
            assert_eq!(SessionId::header(bad), None);
        }
    }
}
