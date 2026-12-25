//! GitHub Actions' filter patterns: the branch and tag lists of `on:`, and
//! the file patterns of `hashFiles()`.

mod compile;
#[cfg(test)]
mod tests;

use alloc::string::String;
use alloc::vec::Vec;
use compile::{Atom, Count, Pattern};

/// Matches texts against patterns.
pub struct Glob;

impl Glob {
    /// Whether `text` matches one pattern.
    #[must_use]
    pub fn matches(pattern: &str, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        Self::walk(&Pattern::compile(pattern), &chars)
    }

    /// Whether `text` passes a list: included by the last pattern that
    /// matches it, where a `!` pattern excludes.
    #[must_use]
    pub fn filter(patterns: &[String], text: &str) -> bool {
        let mut included = false;
        for pattern in patterns {
            match pattern.strip_prefix('!') {
                Some(excluded) if Self::matches(excluded, text) => included = false,
                None if Self::matches(pattern, text) => included = true,
                _ => {}
            }
        }
        included
    }

    fn walk(pattern: &[(Atom, Count)], text: &[char]) -> bool {
        let Some(((atom, count), rest)) = pattern.split_first() else {
            return text.is_empty();
        };
        match (atom, count) {
            (Atom::Star | Atom::DoubleStar, _) => {
                for taken in 0..=text.len() {
                    if Self::walk(rest, &text[taken..]) {
                        return true;
                    }
                    if taken < text.len() && !atom.takes(text[taken]) {
                        return false;
                    }
                }
                false
            }
            (_, Count::One) => Self::step(atom, rest, text),
            (_, Count::ZeroOrOne) => Self::walk(rest, text) || Self::step(atom, rest, text),
            (_, Count::OneOrMore) => {
                let mut taken = 0;
                while taken < text.len() && atom.takes(text[taken]) {
                    taken += 1;
                    if Self::walk(rest, &text[taken..]) {
                        return true;
                    }
                }
                false
            }
        }
    }

    /// One character for `atom`, then the rest of the pattern.
    fn step(atom: &Atom, rest: &[(Atom, Count)], text: &[char]) -> bool {
        text.split_first()
            .is_some_and(|(first, after)| atom.takes(*first) && Self::walk(rest, after))
    }
}
