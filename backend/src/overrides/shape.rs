//! The one shape an `overrides.nix` body may have.
//!
//! The file is evaluated as root by every rebuild, so it may hold nothing
//! but `losos.<key> = <literal>;` lines inside one attribute set, under an
//! optional `{ ... }:` or `_:` header. Anything else is refused here.

use crate::options::{nix_string, nix_string_list};

/// Why a body is not of the allowed shape. Each reads as a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeError {
    Module,
    Syntax,
    Statement,
    Literal,
    Interpolation,
    Multiline,
    LineEnd,
}

impl ShapeError {
    /// The sentence the owner reads; part of the HTTP contract.
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::Module => "nix config must be one attribute set, under an optional { ... }: or _: header",
            Self::Syntax => "nix config must not use /* */ comments or '' strings",
            Self::Statement => "nix config may only assign losos.* options, one losos.<name> = <value>; each",
            Self::Literal => "nix config values must be plain literals: true, false, null, a number, a string or a list of strings",
            Self::Interpolation => "nix config must not contain Nix interpolation",
            Self::Multiline => "each nix config assignment must sit on one line",
            Self::LineEnd => "nix config lines must end in a line feed",
        }
    }
}

/// A scanner over a body that knows where double-quoted strings start and end.
struct Scan<'a> {
    text: &'a str,
}

impl<'a> Scan<'a> {
    /// Whether a line ends in anything but a line feed or CR LF.
    fn has_other_line_end(&self) -> bool {
        self.text
            .split('\r')
            .skip(1)
            .any(|rest| !rest.starts_with('\n'))
    }

    /// The body without its `#` comments, refusing `/* */` and `''`.
    fn without_comments(&self) -> Result<String, ShapeError> {
        let mut out = String::with_capacity(self.text.len());
        let mut chars = self.text.chars().peekable();
        let mut in_string = false;
        while let Some(c) = chars.next() {
            if in_string {
                out.push(c);
                match c {
                    '\\' => out.extend(chars.next()),
                    '"' => in_string = false,
                    _ => {}
                }
                continue;
            }
            match (c, chars.peek()) {
                ('#', _) => {
                    while chars.peek().is_some_and(|n| *n != '\n') {
                        chars.next();
                    }
                }
                ('/', Some('*')) | ('\'', Some('\'')) => return Err(ShapeError::Syntax),
                ('"', _) => {
                    in_string = true;
                    out.push(c);
                }
                _ => out.push(c),
            }
        }
        if in_string {
            return Err(ShapeError::Syntax);
        }
        Ok(out)
    }

    /// The text cut at every `;` outside a string.
    fn statements(&self) -> Vec<&'a str> {
        let mut out = Vec::new();
        let (mut start, mut in_string, mut escaped) = (0, false, false);
        for (i, c) in self.text.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' if in_string => escaped = true,
                '"' => in_string = !in_string,
                ';' if !in_string => {
                    out.push(&self.text[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        out.push(&self.text[start..]);
        out
    }
}

/// One statement's text, checked as `losos.<key> = <literal>`.
struct Statement<'a>(&'a str);

impl Statement<'_> {
    fn check(&self) -> Result<(), ShapeError> {
        let text = self.0.trim();
        if text.contains('\n') {
            return Err(ShapeError::Multiline);
        }
        let (lhs, rhs) = text.split_once('=').ok_or(ShapeError::Statement)?;
        let key = lhs
            .trim()
            .strip_prefix("losos.")
            .ok_or(ShapeError::Statement)?;
        let named = key
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()));
        if !named {
            return Err(ShapeError::Statement);
        }
        let value = rhs.trim();
        if value.contains("${") {
            return Err(ShapeError::Interpolation);
        }
        if Self::is_literal(value) {
            Ok(())
        } else {
            Err(ShapeError::Literal)
        }
    }

    fn is_literal(value: &str) -> bool {
        let digits = value.strip_prefix('-').unwrap_or(value);
        let number = !digits.is_empty()
            && digits.split('.').count() <= 2
            && digits
                .split('.')
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
        matches!(value, "true" | "false" | "null")
            || number
            || nix_string(value).is_some()
            || nix_string_list(value).is_some()
    }
}

/// An `overrides.nix` body on its way to the file.
pub struct Body<'a>(pub &'a str);

impl Body<'_> {
    /// Check that the body is only `losos.<key> = <literal>;` statements in
    /// one attribute set, so the line-based readers see all the Nix there is.
    pub(crate) fn check_shape(&self) -> Result<(), ShapeError> {
        let scan = Scan { text: self.0 };
        if scan.has_other_line_end() {
            return Err(ShapeError::LineEnd);
        }
        let code = scan.without_comments()?;
        let set = Self::strip_header(&code).trim();
        let inner = set
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .ok_or(ShapeError::Module)?;
        let mut parts = Scan { text: inner }.statements();
        // The text after the last `;` must be empty: every statement ends in one.
        if !parts.pop().unwrap_or_default().trim().is_empty() {
            return Err(ShapeError::Statement);
        }
        parts.iter().try_for_each(|s| Statement(s).check())
    }

    /// The code after an optional `{ ... }:` or `_:` header.
    fn strip_header(code: &str) -> &str {
        let code = code.trim_start();
        let after = |text: &'_ str, tokens: &[&str]| -> Option<usize> {
            let mut rest = text;
            for token in tokens {
                rest = rest.trim_start().strip_prefix(token)?;
            }
            Some(text.len() - rest.len())
        };
        [&["_", ":"][..], &["{", "...", "}", ":"][..]]
            .iter()
            .find_map(|tokens| after(code, tokens))
            .map_or(code, |n| &code[n..])
    }
}

#[cfg(test)]
mod tests;
