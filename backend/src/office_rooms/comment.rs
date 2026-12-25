//! One comment on a document's marked text: what the page sends, and the
//! event LosOS Chat draws from it.

use serde::Deserialize;
use serde_json::{json, Value};

/// A comment, as the page asks for it and as the event carries it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(get(file_id), set(name))]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    file_id: i64,
    /// The document's name, filled in from its room, never from the page.
    #[serde(default, skip_deserializing)]
    name: String,
    /// The stable id of the mark in the document.
    anchor: String,
    /// The marked text.
    quote: String,
    /// What the person wrote about it.
    #[serde(default)]
    text: String,
    /// Who made the comment, as a display name.
    #[serde(default)]
    author: String,
}

impl Comment {
    /// A mark id, the text it is on and something said about it.
    #[must_use]
    pub fn complete(&self) -> bool {
        super::plain_anchor(&self.anchor)
            && !self.quote.trim().is_empty()
            && !self.text.trim().is_empty()
    }

    /// Signs it with the name the page gave, else the person's display
    /// name, else their sign-in name.
    pub fn sign(&mut self, display_name: &str, name: &str) {
        let shown = [self.author.trim(), display_name.trim()]
            .into_iter()
            .find(|n| !n.is_empty())
            .unwrap_or(name);
        self.author = shown.to_string();
    }

    /// The event body, which other Matrix clients show without knowing
    /// this event type.
    #[must_use]
    pub fn body(&self) -> String {
        format!(
            "{} on “{}”: {}",
            self.author,
            self.quote.trim(),
            self.text.trim()
        )
    }

    #[must_use]
    pub fn html(&self, permalink: &str) -> String {
        format!(
            "{} on <a href=\"{}\">{}</a>: “{}”<br>{}",
            Self::escape(&self.author),
            Self::escape(permalink),
            Self::escape(&self.name),
            Self::escape(self.quote.trim()),
            Self::escape(self.text.trim())
        )
    }

    /// The permalink's hash, also the mark's id.
    #[must_use]
    pub fn fragment(&self) -> String {
        format!("comment-{}", self.anchor)
    }

    /// The link into the document at the marked text.
    #[must_use]
    pub fn permalink(&self, base: &str) -> String {
        format!(
            "{base}/cloud/office/{}#{}",
            self.file_id,
            Self::encode(&self.fragment())
        )
    }

    /// The content of the custom event. The `m.notice`-shaped fields let
    /// other clients show something readable; the rest is for LosOS Chat.
    #[must_use]
    pub fn event(&self, link: &str) -> Value {
        json!({
            "msgtype": "m.notice",
            "body": self.body(),
            "format": "org.matrix.custom.html",
            "formatted_body": self.html(link),
            "fileId": self.file_id,
            "name": self.name,
            "anchor": self.anchor,
            "quote": self.quote,
            "text": self.text,
            "author": self.author,
            "permalink": link,
        })
    }

    /// Percent-encodes a URL fragment (RFC 3986 unreserved set).
    fn encode(text: &str) -> String {
        text.bytes()
            .map(|b| {
                if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                    char::from(b).to_string()
                } else {
                    format!("%{b:02X}")
                }
            })
            .collect()
    }

    fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }
}

#[cfg(test)]
mod tests;
