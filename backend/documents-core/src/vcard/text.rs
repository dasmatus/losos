//! The text of a card's values: escapes, bounds, labels and folding.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use super::Bound;

/// A piece of a card's text.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Text<'a>(&'a str);

impl<'a> Text<'a> {
    /// Split on `at` outside double quotes.
    pub(super) fn split_unquoted(&self, at: char) -> Vec<&'a str> {
        let mut out = Vec::new();
        let mut quoted = false;
        let mut start = 0;
        for (i, letter) in self.0.char_indices() {
            if letter == '"' {
                quoted = !quoted;
            } else if letter == at && !quoted {
                out.push(&self.0[start..i]);
                start = i + letter.len_utf8();
            }
        }
        out.push(&self.0[start..]);
        out
    }

    /// Split on `at` where it is not escaped by a backslash; the pieces keep
    /// their escapes.
    pub(super) fn split_escaped(&self, at: char) -> Vec<String> {
        let mut out = vec![];
        let mut piece = String::new();
        let mut letters = self.0.chars();
        while let Some(letter) = letters.next() {
            if letter == '\\' {
                piece.push(letter);
                piece.extend(letters.next());
            } else if letter == at {
                out.push(core::mem::take(&mut piece));
            } else {
                piece.push(letter);
            }
        }
        out.push(piece);
        out
    }

    pub(super) fn unescape(&self) -> String {
        let mut out = String::with_capacity(self.0.len());
        let mut letters = self.0.chars();
        while let Some(letter) = letters.next() {
            if letter != '\\' {
                out.push(letter);
                continue;
            }
            match letters.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(other) => out.push(other),
                None => {}
            }
        }
        out
    }

    pub(super) fn escape(&self) -> String {
        let mut out = String::with_capacity(self.0.len());
        for letter in self.0.chars() {
            match letter {
                '\\' => out.push_str("\\\\"),
                ';' => out.push_str("\\;"),
                ',' => out.push_str("\\,"),
                '\n' => out.push_str("\\n"),
                '\r' => {}
                other => out.push(other),
            }
        }
        out
    }

    /// At most `max` characters, no control character but a line break.
    pub(super) fn clip(&self, max: usize) -> String {
        self.0
            .chars()
            .filter(|letter| *letter == '\n' || !letter.is_control())
            .take(max)
            .collect()
    }

    /// One field: trimmed and clipped.
    pub(super) fn field(&self) -> String {
        Text(self.0.trim()).clip(Bound::Field.size())
    }

    /// A label as one short lower-case word set: what a TYPE or an
    /// `X-ABLabel` said, in the words the page translates where it can.
    pub(super) fn label(&self) -> String {
        let said = self.0.trim();
        let said = said.trim_start_matches("_$!<").trim_end_matches(">!$_");
        let lower = said.to_lowercase();
        match lower.as_str() {
            "cell" | "mobile" | "iphone" => "mobile".to_string(),
            "home" | "work" | "fax" | "pager" | "other" | "main" => lower,
            "homepage" => "home".to_string(),
            "" => String::new(),
            _ => Text(said).clip(32),
        }
    }

    /// Add this content line to `out`, folded at 75 octets, never inside a
    /// character.
    pub(super) fn fold(&self, out: &mut String) {
        let mut width = 0;
        for letter in self.0.chars() {
            let length = letter.len_utf8();
            if width + length > 75 {
                out.push_str("\r\n ");
                width = 1;
            }
            out.push(letter);
            width += length;
        }
        out.push_str("\r\n");
    }
}
