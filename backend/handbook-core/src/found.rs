//! The parts that were found: what the model reads of them, and the links a
//! person follows.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use crate::Language;

/// One part of a page.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Part {
    /// The page and its heading: `Backup and erase › Restore`.
    title: String,
    /// Its address on the box: `/handbook/manual/backup-and-erase/#restore`.
    href: String,
    text: String,
}

/// The parts that answer one question, the best first. Never empty.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(parts), copy(language), new)]
pub struct Found {
    language: Language,
    parts: Vec<Part>,
}

impl Found {
    /// The line of a system prompt that says what the parts are.
    #[must_use]
    pub fn rule() -> &'static str {
        "LosOS is the system this box runs. Material titled \"LosOS handbook\" is the box's own \
manual: it says how LosOS works. Where it gives steps, give those steps and no others."
    }

    /// The parts between `<material>` tags, as every ask gives its material.
    #[must_use]
    pub fn material(&self) -> String {
        let mut out = String::new();
        for part in &self.parts {
            let title = part.title.replace('"', "'");
            let text = part.text.replace("</material>", "</ material>");
            let _ = write!(
                out,
                "<material title=\"LosOS handbook, {title}\">\n{text}\n</material>\n\n"
            );
        }
        out
    }

    /// Where the parts are, each address once: a long section is several parts.
    #[must_use]
    pub fn places(&self) -> Vec<&Part> {
        let mut places: Vec<&Part> = Vec::new();
        for part in &self.parts {
            if places.iter().all(|known| known.href != part.href) {
                places.push(part);
            }
        }
        places
    }

    /// One line of Markdown with a link to each place, for a chat.
    #[must_use]
    pub fn links(&self) -> String {
        let links: Vec<String> = self
            .places()
            .into_iter()
            .map(|part| format!("[{}]({})", part.title, part.href))
            .collect();
        format!("{}: {}", self.language.handbook(), links.join(", "))
    }
}

#[cfg(test)]
mod tests;
