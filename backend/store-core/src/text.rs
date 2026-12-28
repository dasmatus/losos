//! The checks on one piece of text from a request or a catalogue.

use alloc::{
    format,
    string::{String, ToString},
};
use serde_json::Value;

use crate::Invalid;

/// Checks that hand back the text they passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text;

impl Text {
    /// One bounded, printable string. Control characters are refused everywhere
    /// because these values land in JSON, file names, links and the journal.
    #[must_use]
    pub fn clean(raw: &str, max_chars: usize) -> Option<String> {
        let text = raw.trim();
        if text.is_empty() || text.chars().count() > max_chars {
            return None;
        }
        if text.chars().any(char::is_control) {
            return None;
        }
        Some(text.to_string())
    }

    /// Ids are safe in a file name and in one URL segment. A colon/namespace
    /// prefix keeps sources apart; no `/`, `?`, `#`, whitespace or dot segments.
    ///
    /// # Errors
    /// The text is not such an id.
    pub fn id(raw: &str) -> Result<String, Invalid> {
        let text = Self::clean(raw, 220).ok_or_else(|| Invalid::new("not a usable id".into()))?;
        if !text.chars().all(Self::names_well) || text.starts_with('.') || text.contains("..") {
            return Err(Invalid::new("not a usable id".into()));
        }
        Ok(text)
    }

    /// Whether an id or a setting's name may hold `letter`.
    pub(crate) fn names_well(letter: char) -> bool {
        letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.' | ':')
    }

    pub(crate) fn slug(raw: &str) -> Result<String, Invalid> {
        let text = Self::clean(raw, 48)
            .ok_or_else(|| Invalid::new("assistantSlug is not usable".into()))?;
        if !text
            .chars()
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-')
        {
            return Err(Invalid::new(
                "assistantSlug is lowercase letters, digits and dashes".into(),
            ));
        }
        Ok(text)
    }

    pub(crate) fn repo_url(raw: &str) -> Result<String, Invalid> {
        let text =
            Self::clean(raw, 300).ok_or_else(|| Invalid::new("repoUrl is not usable".into()))?;
        let lower = text.to_ascii_lowercase();
        if !["https://", "http://", "ssh://", "git://", "git@"]
            .iter()
            .any(|start| lower.starts_with(start))
        {
            return Err(Invalid::new(
                "repoUrl must be an https, ssh, git or git@ address".into(),
            ));
        }
        Ok(text)
    }

    /// A field of a request that holds a string with something in it.
    pub(crate) fn field(doc: &Value, key: &str) -> Option<String> {
        doc.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string)
    }

    pub(crate) fn id_field(doc: &Value, key: &str) -> Result<String, Invalid> {
        let raw =
            Self::field(doc, key).ok_or_else(|| Invalid::new(format!("{key} must be a string")))?;
        Self::id(&raw).map_err(|error| Invalid::new(format!("{key}: {error}")))
    }
}
