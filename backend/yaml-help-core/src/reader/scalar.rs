//! The words of a line: blanks, dashes, keys and values.

use core::ops::Range;

/// A key: its letters without quotes, and where what follows its `:` begins.
#[derive(losos_fields::Fields)]
#[fields(get(name, after))]
pub(super) struct Key {
    name: Range<usize>,
    after: usize,
}

pub(super) struct Scalar;

impl Scalar {
    /// How many blanks a text begins with.
    pub(super) fn blanks(text: &str) -> usize {
        text.len() - text.trim_start_matches([' ', '\t']).len()
    }

    /// The width of a list item's dash and the blanks after it.
    pub(super) fn dash(text: &str) -> Option<usize> {
        let rest = text.strip_prefix('-')?;
        let blanks = Self::blanks(rest);
        (rest.is_empty() || blanks > 0).then_some(1 + blanks)
    }

    /// The key a text begins with.
    pub(super) fn key(text: &str) -> Option<Key> {
        let ends = |at: usize| {
            let rest = text.get(at..)?;
            let colon = at + Self::blanks(rest);
            let after = text.get(colon..)?.strip_prefix(':')?;
            (after.is_empty() || after.starts_with([' ', '\t'])).then_some(colon + 1)
        };
        let first = text.chars().next()?;
        if matches!(first, '"' | '\'') {
            let inside = Self::quoted(&text[1..], first);
            let name = 1..1 + inside;
            return Some(Key {
                after: ends(name.end + 1)?,
                name,
            });
        }
        if "[]{}#&*!|>%@`".contains(first) {
            return None;
        }
        let written = Self::plain(text);
        let mut colons = written.match_indices(':');
        let (end, after) = colons.find_map(|(at, _)| Some((at, ends(at)?)))?;
        let name = 0..text[..end].trim_end().len();
        Some(Key { name, after })
    }

    /// The width of the blanks, anchors and tags before a value.
    pub(super) fn marks(text: &str) -> usize {
        let mut at = Self::blanks(text);
        while text[at..].starts_with(['&', '!']) {
            let rest = &text[at..];
            let mark = rest.find([' ', '\t']).unwrap_or(rest.len());
            at += mark + Self::blanks(&rest[mark..]);
        }
        at
    }

    /// A plain value: up to a comment or the end of the line.
    pub(super) fn plain(text: &str) -> &str {
        let line = text.split('\n').next().unwrap_or_default();
        line.split(" #").next().unwrap_or_default().trim_end()
    }

    /// How many bytes stand between a quote, already passed, and the one
    /// that closes it. Without one the line ends it.
    pub(super) fn quoted(text: &str, quote: char) -> usize {
        let mut letters = text.char_indices().peekable();
        while let Some((at, letter)) = letters.next() {
            if letter == '\\' && quote == '"' {
                letters.next();
            } else if letter == quote {
                if quote == '"' || letters.peek().is_none_or(|(_, next)| *next != quote) {
                    return at;
                }
                letters.next();
            }
        }
        text.find('\n').unwrap_or(text.len())
    }
}
