//! Nix literals: the strings and lists of strings a setting may hold.

use alloc::string::String;
use alloc::vec::Vec;

/// One Nix literal, as the file spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Literal<'a>(&'a str);

impl Literal<'_> {
    /// The content of one double-quoted string, or `None` when this is not
    /// exactly one. The escapes are Nix's (`\"`, `\\`, `\n`, `\t`, `\r`,
    /// `\$`); any other character after a backslash stands for itself.
    #[must_use]
    pub fn string(self) -> Option<String> {
        let inner = self.0.strip_prefix('"')?.strip_suffix('"')?;
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => out.push(match chars.next()? {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    other => other,
                }),
                // An unescaped quote means there were two strings, not one.
                '"' => return None,
                other => out.push(other),
            }
        }
        Some(out)
    }

    /// The elements of one `[ "a" "b" ]`, or `None` when this is not exactly
    /// one list of strings on one line.
    #[must_use]
    pub fn string_list(self) -> Option<Vec<String>> {
        let inner = self.0.strip_prefix('[')?.strip_suffix(']')?;
        let mut items = Vec::new();
        let mut rest = inner.trim_start();
        while !rest.is_empty() {
            let (first, after) = rest.split_at(Literal(rest).first_string_end()?);
            items.push(Literal(first).string()?);
            if !after.is_empty() && !after.starts_with(char::is_whitespace) {
                return None;
            }
            rest = after.trim_start();
        }
        Some(items)
    }

    /// Whether it is something other than `false`, `null`, `""` and `[ ]`.
    pub(super) fn holds(self) -> bool {
        !matches!(self.0, "false" | "null" | "\"\"")
            && self.string_list().is_none_or(|items| !items.is_empty())
    }

    /// Where the string this starts with ends, escaped quotes skipped.
    fn first_string_end(self) -> Option<usize> {
        let bytes = self.0.strip_prefix('"')?.as_bytes();
        let mut at = 0;
        loop {
            match bytes.get(at)? {
                b'\\' => at += 2,
                b'"' => return Some(at + 2),
                _ => at += 1,
            }
        }
    }

    /// `text` spelled as a Nix string.
    #[must_use]
    pub fn quote(text: &str) -> String {
        let mut out = String::with_capacity(text.len() + 2);
        out.push('"');
        for c in text.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                '\r' => out.push_str("\\r"),
                other => out.push(other),
            }
        }
        out.push('"');
        out
    }
}
