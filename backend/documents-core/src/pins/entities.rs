//! XML's own five entities, in and out.

use alloc::string::String;

pub(super) struct Entities;

impl Entities {
    pub(super) fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }

    pub(super) fn decode(text: &str) -> String {
        text.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&")
    }

    /// [`Entities::decode`] for a whole vCard, whose line ends LosOS Cloud
    /// writes as character references.
    pub(super) fn decode_lines(text: &str) -> String {
        // Before `&amp;`, so an escaped reference stays text.
        Self::decode(&text.replace("&#13;", "\r").replace("&#xD;", "\r"))
    }
}
