//! Which part of a link or a tag a place is in.

use alloc::string::{String, ToString};

use crate::markdown::Markdown;

/// `from` is the byte its written letters start at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Spot {
    /// `[[Comp`
    Link { from: usize },
    /// `[[Compost#Lay`, or `[[#Lay` for a heading of the text itself.
    Heading { from: usize, target: String },
    /// `#gard`
    Tag { from: usize, typed: String },
}

impl Spot {
    pub(crate) fn at(text: &str, at: usize) -> Option<Spot> {
        let line = text[..at].rfind('\n').map_or(0, |end| end + 1);
        let before = &text[line..at];
        let spot = match before.rfind("[[") {
            Some(open) if !before[open..].contains(']') => {
                Spot::link(&before[open + 2..], line + open + 2)
            }
            _ => Spot::tag(before, line),
        }?;
        Markdown::of(text).is_prose(text, at).then_some(spot)
    }

    /// What a link shows instead of its target is the writer's own.
    fn link(inner: &str, from: usize) -> Option<Spot> {
        if inner.contains('|') {
            return None;
        }
        let Some((target, heading)) = inner.split_once('#') else {
            return Some(Spot::Link { from });
        };
        let last = heading.rfind('#').map_or(0, |hash| hash + 1);
        let block = heading[last..].starts_with('^');
        (!block).then(|| Spot::Heading {
            from: from + target.len() + 1 + last,
            target: target.trim().to_string(),
        })
    }

    /// A `#` alone at the start of a line may be a heading. Digits alone are
    /// a number.
    fn tag(before: &str, line: usize) -> Option<Spot> {
        let hash = before.rfind('#')?;
        let typed = &before[hash + 1..];
        let ahead = &before[..hash];
        let apart = ahead
            .chars()
            .next_back()
            .is_none_or(|letter| letter.is_whitespace() || "([{,;".contains(letter));
        let heading = typed.is_empty() && ahead.trim().is_empty();
        let number = !typed.is_empty() && typed.chars().all(|letter| letter.is_ascii_digit());
        let tag = apart && !heading && !number && typed.chars().all(Spot::in_tag);
        tag.then(|| Spot::Tag {
            from: line + hash + 1,
            typed: typed.to_string(),
        })
    }

    /// Whether a tag can hold a letter.
    pub(crate) fn in_tag(letter: char) -> bool {
        letter.is_alphanumeric() || matches!(letter, '_' | '-' | '/')
    }

    pub(crate) fn from(&self) -> usize {
        match self {
            Spot::Link { from } | Spot::Heading { from, .. } | Spot::Tag { from, .. } => *from,
        }
    }
}
