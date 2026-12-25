//! The source as text: its lines, and where a name stands in it.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::{Names, Problem};

/// An app's source.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct SourceText<'a>(&'a str);

impl SourceText<'_> {
    /// The line, from 1, that a byte offset is on.
    #[must_use]
    pub fn line_of(&self, offset: u32) -> usize {
        let end = (offset as usize).min(self.0.len());
        self.0[..end].matches('\n').count() + 1
    }

    /// The text of a line, trimmed and cut short, for a sentence about it.
    #[must_use]
    pub fn line_text(&self, line: usize) -> String {
        let text = self.0.lines().nth(line - 1).unwrap_or("").trim();
        if text.chars().count() > 80 {
            let cut: String = text.chars().take(77).collect();
            format!("{cut}...")
        } else {
            text.to_string()
        }
    }

    /// The first place a name stands as a word in the source, as a line.
    #[must_use]
    pub fn first_use(&self, name: &str) -> Option<usize> {
        let bytes = self.0.as_bytes();
        let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$';
        let mut from = 0;
        while let Some(at) = self.0[from..].find(name) {
            let start = from + at;
            let end = start + name.len();
            let before = start == 0 || !word(bytes[start - 1]);
            let after = end >= bytes.len() || !word(bytes[end]);
            if before && after {
                return Some(self.line_of(u32::try_from(start).unwrap_or(u32::MAX)));
            }
            from = end;
        }
        None
    }

    /// A sentence for each of `used`, the names the app uses and does not
    /// make, that nothing else makes either, in line order.
    pub fn unknown_names(&self, used: impl IntoIterator<Item = String>) -> Vec<String> {
        let mut unknown: Vec<(usize, String)> = used
            .into_iter()
            .filter(|name| !Names::bound(name))
            .map(|name| (self.first_use(&name).unwrap_or(0), name))
            .collect();
        unknown.sort();
        unknown
            .iter()
            .map(|(line, name)| {
                let line = Some(*line).filter(|line| *line > 0);
                Problem::Unknown { line, name }.to_string()
            })
            .collect()
    }

    /// A sentence for each `losos.x` the frame's object does not have.
    #[must_use]
    pub fn unknown_members(&self) -> Vec<String> {
        self.losos_members()
            .iter()
            .map(|member| {
                let line = self.first_use(&format!("losos.{member}")).unwrap_or(1);
                Problem::LososMember { line, member }.to_string()
            })
            .collect()
    }

    fn losos_members(&self) -> Vec<String> {
        let bytes = self.0.as_bytes();
        let mut found: Vec<String> = Vec::new();
        let mut from = 0;
        while let Some(at) = self.0[from..].find("losos.") {
            let start = from + at;
            from = start + "losos.".len();
            let word_before = start > 0
                && (bytes[start - 1].is_ascii_alphanumeric()
                    || bytes[start - 1] == b'_'
                    || bytes[start - 1] == b'.');
            if word_before {
                continue;
            }
            let member: String = self.0[from..]
                .chars()
                .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
                .collect();
            if !member.is_empty() && !Names::Losos.has(&member) && !found.contains(&member) {
                found.push(member);
            }
        }
        found
    }
}
