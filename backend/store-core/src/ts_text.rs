//! Reading literals out of a TypeScript source without a parser. Anything of
//! another shape reads as nothing.

use alloc::string::String;

use crate::Text;

/// A piece of TypeScript source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), get, new)]
pub(crate) struct Script<'a>(&'a str);

impl<'a> Script<'a> {
    /// The single-quoted literal whose opening quote ends `needle`.
    pub(crate) fn quoted(self, needle: &str) -> Option<String> {
        let at = self.0.find(needle)? + needle.len();
        Self::literal(&self.0[at..])
    }

    /// One single-quoted item of an array literal, e.g. `'npx'` in
    /// `command: ['npx', 'server']`. Unlike [`Self::quoted`] this reads the
    /// opening quote itself, so the first command token is not lost.
    pub(crate) fn array_item(raw: &str) -> Option<String> {
        Self::literal(raw.trim().strip_prefix('\'')?)
    }

    /// The text up to the closing quote, its escapes undone.
    fn literal(rest: &str) -> Option<String> {
        let mut out = String::new();
        let mut escaped = false;
        for letter in rest.chars() {
            if escaped {
                out.push(match letter {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                });
                escaped = false;
            } else if letter == '\\' {
                escaped = true;
            } else if letter == '\'' {
                return Text::clean(&out, 600);
            } else {
                out.push(letter);
            }
        }
        None
    }

    /// The inside of the array literal named by `key`.
    pub(crate) fn array(self, key: &str) -> Option<Script<'a>> {
        let at = self.0.find(&alloc::format!("{key}: ["))?;
        let open = at + key.len() + ": ".len();
        let mut depth = 0usize;
        let mut quote = None;
        let mut escaped = false;
        for (offset, byte) in self.0.bytes().enumerate().skip(open) {
            if let Some(end) = quote {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == end {
                    quote = None;
                }
                continue;
            }
            match byte {
                b'\'' | b'"' | b'`' => quote = Some(byte),
                b'[' => depth += 1,
                b']' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(Script(&self.0[open + 1..offset]));
                    }
                }
                _ => {}
            }
        }
        None
    }
}
