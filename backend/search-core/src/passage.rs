//! The part of a text a hit shows: the few words around the match. The words
//! are read one after another and not held, since a text can have half a
//! million of them.

use crate::window::{Finder, Match};
use crate::words::{Wanted, Word, Words};
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

/// How much of the text is shown.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Shown {
    Words = 14,
    /// Characters at each end of anything longer without a mark in it.
    Characters = 200,
}

/// A part of a text, and the words asked for.
pub struct Passage<'text> {
    text: &'text str,
    wanted: &'text [Wanted],
    words: Vec<Word>,
    begins: bool,
    ends: bool,
}

impl<'text> Passage<'text> {
    /// None when the text lacks one of the words asked for, or they were not
    /// found before `late` said yes.
    #[must_use]
    pub fn find(
        text: &'text str,
        wanted: &'text [Wanted],
        late: impl Fn() -> bool,
    ) -> Option<Self> {
        let window = Finder::new(wanted).best(text, late)?;
        let shown = (Shown::Words as usize).max(window.end - window.first);
        let spare = shown - (window.end - window.first);
        let end = window.first.saturating_sub(spare / 2) + shown;
        // The last words of a short text are shown with more before them.
        let mut words = VecDeque::new();
        let mut first = 0;
        let mut ends = true;
        for (number, word) in Words::of(text).enumerate() {
            if number == end {
                ends = false;
                break;
            }
            if words.len() == shown {
                words.pop_front();
                first += 1;
            }
            words.push_back(word);
        }
        Some(Self {
            text,
            wanted,
            words: words.into(),
            begins: first == 0,
            ends,
        })
    }

    /// The passage with STX and ETX around each match, and an ellipsis where
    /// the text goes on.
    #[must_use]
    pub fn marked(&self) -> String {
        let place = |word: Option<&Word>| word.map_or(0..0, |word| word.place.clone());
        let mut at = if self.begins {
            0
        } else {
            place(self.words.first()).start
        };
        let end = if self.ends {
            self.text.len()
        } else {
            place(self.words.last()).end
        };
        let mut out = String::from(if self.begins { "" } else { "…" });
        for found in self.matches() {
            let place = self.words[found.first].place.start..self.words[found.last].place.end;
            if place.start < at {
                continue;
            }
            self.shorten(at..place.start, &mut out);
            out.push('\u{2}');
            self.shorten(place.clone(), &mut out);
            out.push('\u{3}');
            at = place.end;
        }
        self.shorten(at..end, &mut out);
        if !self.ends {
            out.push('…');
        }
        out
    }

    /// What is marked, the longer of two that begin together first.
    fn matches(&self) -> Vec<Match> {
        let mut matches = Vec::new();
        for last in 0..self.words.len() {
            for (wanted, ask) in self.wanted.iter().enumerate() {
                if ask.ends(&self.words[..=last]) {
                    matches.push(Match {
                        first: last + 1 - ask.parts(),
                        last,
                        wanted,
                    });
                }
            }
        }
        matches.sort_by_key(|found| (found.first, usize::MAX - found.last));
        matches
    }

    /// Add a piece of the text, without the middle when it is very long and
    /// without characters that would read as marks.
    fn shorten(&self, place: Range<usize>, out: &mut String) {
        let piece = &self.text[place];
        let plain = |letter: &char| !matches!(letter, '\u{2}' | '\u{3}');
        let kept = Shown::Characters as usize;
        let head = piece.char_indices().nth(kept);
        let tail = piece.char_indices().nth_back(kept - 1);
        match (head, tail) {
            (Some((head, _)), Some((tail, _))) if head < tail => {
                out.extend(piece[..head].chars().filter(plain));
                out.push('…');
                out.extend(piece[tail..].chars().filter(plain));
            }
            _ => out.extend(piece.chars().filter(plain)),
        }
    }
}

#[cfg(test)]
mod tests;
