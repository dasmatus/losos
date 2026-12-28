//! Lists and mappings in brackets: `[a, b]` and `{ a: 1 }`.

use alloc::{string::ToString, vec::Vec};
use core::ops::Range;

use super::scalar::Scalar;
use crate::entry::{Entry, Path, Role, Step};

pub(super) struct Flow<'a> {
    /// As far as its brackets go.
    text: &'a str,
    at: usize,
    entries: Vec<Entry>,
}

impl<'a> Flow<'a> {
    /// The brackets that open at a byte.
    pub(super) fn new(text: &'a str, at: usize) -> Flow<'a> {
        let end = at + Self::length(&text[at..]);
        Flow {
            text: &text[..end],
            at,
            entries: Vec::new(),
        }
    }

    /// How far brackets go; one that is never closed ends with its line.
    fn length(text: &str) -> usize {
        let mut depth = 0_usize;
        for (at, letter) in text.char_indices() {
            match letter {
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return at + 1;
            }
        }
        text.find('\n').unwrap_or(text.len())
    }

    /// Where it ended, and what stands in it.
    pub(super) fn done(self) -> (usize, Vec<Entry>) {
        (self.at, self.entries)
    }

    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    /// The value at this place.
    pub(super) fn read(&mut self, path: &Path) {
        match self.rest().chars().next() {
            Some('[') => self.list(path),
            Some('{') => self.mapping(path),
            _ => {
                let word = self.word();
                self.push(path, Role::Value, word);
            }
        }
    }

    /// Past blanks and commas to what comes next, or past the closing bracket.
    fn next(&mut self, close: char) -> bool {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\r', '\n', ',']).len();
        let ended = self.rest().starts_with(close);
        self.at += usize::from(ended);
        !ended && self.at < self.text.len()
    }

    fn list(&mut self, path: &Path) {
        self.at += 1;
        let mut count = 0;
        while self.next(']') {
            let before = self.at;
            let mut item = path.clone();
            item.push(Step::Item(count));
            self.read(&item);
            self.at = self.at.max(before + 1);
            count += 1;
        }
    }

    fn mapping(&mut self, path: &Path) {
        self.at += 1;
        while self.next('}') {
            let before = self.at;
            let word = self.word();
            let blanks = Scalar::blanks(self.rest());
            if self.rest()[blanks..].starts_with(':') {
                self.at += blanks + 1;
                let mut inside = path.clone();
                inside.push(Step::key(&self.text[word.clone()]));
                self.push(&inside, Role::Key, word);
                self.at += Scalar::blanks(self.rest());
                if !self.rest().starts_with([',', '}', '\n']) {
                    self.read(&inside);
                }
            } else {
                self.push(path, Role::Inline, word);
            }
            self.at = self.at.max(before + 1);
        }
    }

    /// A word, without its quotes; reading goes on after it.
    fn word(&mut self) -> Range<usize> {
        let rest = self.rest();
        let from = self.at;
        if let Some(quote @ ('"' | '\'')) = rest.chars().next() {
            let inside = Scalar::quoted(&rest[1..], quote);
            self.at = (from + inside + 2).min(self.text.len());
            return from + 1..from + 1 + inside;
        }
        let stops = |(at, letter): (usize, char)| match letter {
            ',' | '[' | ']' | '{' | '}' | '\n' => true,
            ':' => rest[at + 1..].starts_with([' ', '\n', ',', '}']) || rest.len() == at + 1,
            _ => false,
        };
        let length = rest.char_indices().find(|&one| stops(one));
        let written = &rest[..length.map_or(rest.len(), |(at, _)| at)];
        self.at += written.len();
        from..from + written.trim_end().len()
    }

    fn push(&mut self, path: &Path, role: Role, range: Range<usize>) {
        let entry = Entry::build()
            .path(path.clone())
            .role(role)
            .text(self.text[range.clone()].to_string())
            .range(range)
            .column(0);
        self.entries.push(entry.done());
    }
}
