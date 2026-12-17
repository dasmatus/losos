//! One comment on a document's marked text: what the page sends, and the
//! event LosOS Chat draws from it.

use serde::Deserialize;
use serde_json::{json, Value};

/// A comment, as the page asks for it and as the event carries it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub file_id: i64,
    /// The document's name, filled in from its room, never from the page.
    #[serde(default, skip_deserializing)]
    pub name: String,
    /// The stable id of the mark in the document.
    pub anchor: String,
    /// The marked text.
    pub quote: String,
    /// What the person wrote about it.
    #[serde(default)]
    pub text: String,
    /// Who made the comment, as a display name.
    #[serde(default)]
    pub author: String,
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
mod tests {
    use super::Comment;
    use serde_json::json;

    fn comment() -> Comment {
        Comment {
            file_id: 42,
            name: "Notes.paper".into(),
            anchor: "c-01a2b3".into(),
            quote: "The exact sentence".into(),
            text: "Say <who> here".into(),
            author: "Eva".into(),
        }
    }

    #[test]
    fn a_comment_links_to_its_mark_in_the_document() {
        let comment = comment();
        assert_eq!(comment.fragment(), "comment-c-01a2b3");
        let link = comment.permalink("https://box.example");
        assert_eq!(link, "https://box.example/cloud/office/42#comment-c-01a2b3");
        let event = comment.event(&link);
        assert_eq!(event["fileId"], json!(42));
        assert_eq!(event["anchor"], json!("c-01a2b3"));
        assert_eq!(event["quote"], json!("The exact sentence"));
        assert_eq!(event["text"], json!("Say <who> here"));
        assert_eq!(event["msgtype"], json!("m.notice"));
        assert_eq!(
            event["body"],
            json!("Eva on “The exact sentence”: Say <who> here")
        );
        let html = event["formatted_body"].as_str().unwrap_or_default();
        assert!(html.contains("Say &lt;who&gt; here"), "{html}");
    }

    #[test]
    fn a_fragment_with_spaces_and_a_slash_is_encoded() {
        assert_eq!(Comment::encode("comment-a b/c"), "comment-a%20b%2Fc");
    }

    #[test]
    fn a_comment_needs_words_and_a_plain_mark() {
        assert!(comment().complete());
        let empty = Comment {
            text: "  ".into(),
            ..comment()
        };
        assert!(!empty.complete());
        let odd = Comment {
            anchor: "../42".into(),
            ..comment()
        };
        assert!(!odd.complete());
    }

    #[test]
    fn the_page_cannot_name_the_document_and_the_author_falls_back() {
        let sent = json!({"fileId": 7, "name": "Fake", "anchor": "a", "quote": "q", "text": "t"});
        let mut c: Comment = serde_json::from_value(sent).expect("reads");
        assert_eq!(c.name, "");
        c.sign(" ", "eva");
        assert_eq!(c.author, "eva");
        c.author = String::new();
        c.sign("Eva K", "eva");
        assert_eq!(c.author, "Eva K");
    }

    #[test]
    fn a_fragment_with_spaces_and_a_hash_is_encoded() {
        assert_eq!(Comment::encode("comment-a b/c"), "comment-a%20b%2Fc");
    }
}
