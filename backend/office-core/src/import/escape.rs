//! Text and attribute values written into HTML, and read back out of XML.

use alloc::string::String;

/// Escapes and unescapes the characters markup is made of.
pub(super) struct Escape;

impl Escape {
    pub(super) fn text(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    pub(super) fn attr(text: &str) -> String {
        Self::text(text)
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }

    pub(super) fn unescape(text: &str) -> String {
        text.replace("&apos;", "'")
            .replace("&quot;", "\"")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
    }
}
