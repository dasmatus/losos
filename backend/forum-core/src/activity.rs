//! What one person wrote, for the card their name opens.

use alloc::{format, string::String, vec::Vec};
use serde::Serialize;

/// One thing a person wrote where everyone on the box can read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Written {
    /// `topic`, `reply`, `message` (in a channel) or `article`.
    pub kind: String,
    /// The topic's, the channel's or the article's title.
    pub title: String,
    /// The start of the words, on one line.
    pub excerpt: String,
    pub url: String,
    pub at: i64,
}

/// How much of a person's writing one answer carries.
#[derive(Clone, Copy)]
pub enum Most {
    Items,
    ExcerptChars,
}

impl Most {
    #[must_use]
    pub fn size(self) -> usize {
        match self {
            Most::Items => 5,
            Most::ExcerptChars => 140,
        }
    }
}

/// Where something was written, as the store knows it.
#[derive(Debug, Clone)]
pub struct Place {
    /// The topic's or the article's number.
    pub id: i64,
    /// The category's slug, or the article's.
    pub slug: String,
    /// The topic's own link, when it is the conversation under something.
    pub url: Option<String>,
}

impl Place {
    /// Where the words of `author` are read: the article, the channel, the
    /// page a reply comments on, or its topic. Only a path on this box is
    /// taken from the topic's own `url`.
    #[must_use]
    pub fn address(self, kind: &str, author: &str) -> String {
        match kind {
            "article" => format!("/blog/{author}/{}", self.slug),
            "message" => format!("/forum/c/{}", self.slug),
            _ => self
                .url
                .filter(|link| link.starts_with('/') && !link.starts_with("//"))
                .unwrap_or_else(|| format!("/forum/t/{}", self.id)),
        }
    }
}

impl Written {
    /// The start of a text on one line.
    #[must_use]
    pub fn excerpt(body: &str) -> String {
        let line = body.split_whitespace().collect::<Vec<_>>().join(" ");
        let most = Most::ExcerptChars.size();
        if line.chars().count() <= most {
            return line;
        }
        let cut: String = line.chars().take(most).collect();
        format!("{}…", cut.trim_end())
    }
}

#[test]
fn an_excerpt_is_one_line_with_an_end() {
    assert_eq!(Written::excerpt("Who  has\na rake?"), "Who has a rake?");
    let long = "word ".repeat(60);
    let cut = Written::excerpt(&long);
    assert!(cut.ends_with("word…"), "{cut}");
    assert!(cut.chars().count() <= 141);
}

#[test]
fn only_a_path_on_this_box_is_taken_from_a_topic() {
    let place = |url: Option<&str>| Place {
        id: 7,
        slug: "lounge".into(),
        url: url.map(Into::into),
    };
    assert_eq!(place(None).address("message", "eva"), "/forum/c/lounge");
    assert_eq!(place(None).address("article", "eva"), "/blog/eva/lounge");
    assert_eq!(place(None).address("topic", "eva"), "/forum/t/7");
    assert_eq!(
        place(Some("/blog/eva/hello")).address("reply", "ana"),
        "/blog/eva/hello"
    );
    for elsewhere in ["//evil.example/x", "https://evil.example/x"] {
        assert_eq!(place(Some(elsewhere)).address("reply", "ana"), "/forum/t/7");
    }
}
