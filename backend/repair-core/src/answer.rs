//! OpenCode's answer, read out of the text around it.

use alloc::string::String;
use alloc::vec::Vec;

use losos_ai_core::tag::PlainText;
use serde::Deserialize;

use super::{Change, Refused, Veil};

/// What it found, and what it would change.
#[derive(Debug, Clone, PartialEq, Deserialize, losos_fields::Fields)]
#[fields(get(cause, changes, sources))]
pub struct Answer {
    cause: String,
    #[serde(default)]
    changes: Vec<Change>,
    /// The pages it read.
    #[serde(default)]
    sources: Vec<String>,
}

/// How much of an answer the pages show.
#[derive(Debug, Clone, Copy)]
enum Most {
    AnswerBytes = 32 * 1024,
    CauseChars = 600,
    Sources = 5,
    SourceChars = 300,
}

impl Answer {
    /// The JSON object in `text`, alone or in a fenced block.
    ///
    /// # Errors
    /// There is none in the form that was asked for.
    pub fn parse(text: &str) -> Result<Self, Refused> {
        if text.len() > Most::AnswerBytes as usize {
            return Err(Refused::Shape);
        }
        let start = text.find('{').ok_or(Refused::Shape)?;
        let end = text
            .rfind('}')
            .filter(|end| *end > start)
            .ok_or(Refused::Shape)?;
        serde_json::from_str(&text[start..=end]).map_err(|_| Refused::Shape)
    }

    /// The cause as an administrator reads it: with the services' own names,
    /// and with no word on what a placeholder hides.
    #[must_use]
    pub fn told(&self, veil: &Veil) -> String {
        let plain = PlainText::new(&self.cause).bounded(Most::CauseChars as usize);
        veil.told(plain.trim())
    }

    /// The pages it read, as links that are safe to show.
    #[must_use]
    pub fn links(&self) -> Vec<String> {
        self.sources
            .iter()
            .filter(|link| {
                link.starts_with("https://")
                    && link.len() <= Most::SourceChars as usize
                    && link
                        .chars()
                        .all(|letter| letter.is_ascii_graphic() && letter != '"')
            })
            .take(Most::Sources as usize)
            .cloned()
            .collect()
    }
}
