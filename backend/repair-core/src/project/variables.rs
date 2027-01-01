//! The `${NAME}` of a Compose file, filled in. Compose takes them from a
//! file the project cannot ship, so a secret is made and the rest gets the
//! default the file gives, or a mark that says it is open.

use alloc::format;
use alloc::string::{String, ToString};

use serde_json::Value;

use super::made::Made;

/// Fills in the variables of one file.
pub(crate) struct Variables<'a, 'd> {
    made: &'a mut Made<'d>,
}

impl<'a, 'd> Variables<'a, 'd> {
    pub(crate) fn new(made: &'a mut Made<'d>) -> Self {
        Self { made }
    }

    pub(crate) fn fill(&mut self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.text(text),
            Value::Array(items) => items.iter_mut().for_each(|item| self.fill(item)),
            Value::Object(fields) => fields.values_mut().for_each(|field| self.fill(field)),
            _ => {}
        }
    }

    fn text(&mut self, text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find('$') {
            out.push_str(&rest[..at]);
            let after = &rest[at + 1..];
            rest = if let Some(escaped) = after.strip_prefix('$') {
                out.push('$');
                escaped
            } else if let Some(braced) = after.strip_prefix('{') {
                let Some(end) = Self::end(braced) else {
                    out.push_str(&rest[at..]);
                    return out;
                };
                out.push_str(&self.named(&braced[..end]));
                &braced[end + 1..]
            } else {
                let end = after
                    .find(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'))
                    .unwrap_or(after.len());
                if end == 0 {
                    out.push('$');
                } else {
                    out.push_str(&self.named(&after[..end]));
                }
                &after[end..]
            };
        }
        out.push_str(rest);
        out
    }

    /// Where the closing brace is; a default may hold braces of its own.
    fn end(braced: &str) -> Option<usize> {
        let mut depth = 0_usize;
        for (at, letter) in braced.char_indices() {
            match letter {
                '{' => depth += 1,
                '}' if depth == 0 => return Some(at),
                '}' => depth -= 1,
                _ => {}
            }
        }
        None
    }

    /// `NAME`, `NAME:-default`, `NAME-default`, `NAME:?why`.
    fn named(&mut self, inside: &str) -> String {
        let end = inside
            .find(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'))
            .unwrap_or(inside.len());
        let (name, rest) = inside.split_at(end);
        if Made::is_for(name) {
            return self.made.of(&format!("${name}"));
        }
        let rest = rest.strip_prefix(':').unwrap_or(rest);
        match rest.strip_prefix('-') {
            Some(default) => self.text(default),
            None => format!("<{name}>").to_string(),
        }
    }
}
