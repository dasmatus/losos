//! TEXT values: escaped, unescaped and cut to size.

use alloc::string::String;

pub(super) struct Text;

impl Text {
    /// A TEXT value as it reads: `\n`, `\,`, `\;` and `\\` undone.
    pub(super) fn unescape(value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        let mut letters = value.chars();
        while let Some(letter) = letters.next() {
            if letter == '\\' {
                match letters.next() {
                    Some('n' | 'N') => out.push('\n'),
                    Some(other) => out.push(other),
                    None => {}
                }
            } else {
                out.push(letter);
            }
        }
        out
    }

    /// A TEXT value as it is written.
    pub(super) fn escape(value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        for letter in value.chars() {
            match letter {
                '\\' => out.push_str("\\\\"),
                ';' => out.push_str("\\;"),
                ',' => out.push_str("\\,"),
                '\n' => out.push_str("\\n"),
                other if other.is_control() => {}
                other => out.push(other),
            }
        }
        out
    }

    /// The text trimmed, at most `max` characters of it.
    pub(super) fn bounded(text: &str, max: usize) -> String {
        text.trim().chars().take(max).collect()
    }
}
