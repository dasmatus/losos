//! What a note says about itself, read from its Markdown: its properties
//! (the front matter), its tags and the links it makes. Code, inline or
//! fenced, and %%comments%% are skipped, as Obsidian skips them.

use super::front_matter::FrontMatter;
use super::line::{Line, Spoken};
use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

/// Undoes a link's percent encoding, or `None` when that gives no text.
pub type Decode = fn(&str) -> Option<String>;

/// A link as written: the note or file named, before `#` and `|`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(target), new)]
pub struct Link {
    target: String,
    /// `![[…]]`: shown inside the note rather than linked.
    embed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, set(title), edit(aliases, tags, private))]
pub struct Scanned {
    /// The `title` property, when there is one.
    title: Option<String>,
    aliases: Vec<String>,
    /// Without the `#`, as written, properties' and the text's together.
    tags: Vec<String>,
    links: Vec<Link>,
    /// `publish: false` or `private: true`: never on a knowledge base.
    private: bool,
}

impl Scanned {
    /// Read a note.
    #[must_use]
    pub fn note(text: &str, decode: Decode) -> Self {
        let mut out = Scanned::default();
        let (yaml, start) = FrontMatter::split(text);
        if let Some(yaml) = yaml {
            yaml.read(&mut out);
        }
        let mut spoken = Spoken::default();
        for line in text[start..].lines() {
            let Some(shown) = spoken.take(line) else {
                continue;
            };
            let shown = Line::new(&shown);
            Line::new(shown.without_heading()).tags(&mut out.tags);
            shown.wikilinks(&mut out.links);
            shown.markdown_links(decode, &mut out.links);
        }
        let mut seen = BTreeSet::new();
        out.tags
            .retain(|tag| !tag.is_empty() && seen.insert(tag.to_lowercase()));
        out
    }

    /// Read a JSON Canvas file: its file nodes link the files they show, and
    /// its text nodes are Markdown with links of their own.
    #[must_use]
    pub fn canvas(text: &str, decode: Decode) -> Self {
        let mut out = Scanned::default();
        let Ok(doc) = serde_json::from_str::<serde_json::Value>(text) else {
            return out;
        };
        for node in doc["nodes"].as_array().into_iter().flatten() {
            match node["type"].as_str() {
                Some("file") => {
                    if let Some(file) = node["file"].as_str().filter(|file| !file.is_empty()) {
                        out.links.push(Link {
                            target: file.to_owned(),
                            embed: false,
                        });
                    }
                }
                Some("text") => {
                    let inner = Self::note(node["text"].as_str().unwrap_or_default(), decode);
                    out.links.extend(inner.links);
                    out.tags.extend(inner.tags);
                }
                _ => {}
            }
        }
        out
    }
}
