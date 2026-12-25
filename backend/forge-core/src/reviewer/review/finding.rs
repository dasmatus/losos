//! What the model says about a line, read and held to the diff.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::reviewer::patch::Piece;

/// A finding the model wrote, before it is checked.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(text))]
pub(super) struct Finding {
    line: u32,
    quote: Option<String>,
    text: String,
}

impl Finding {
    /// Read the model's answer to [`Question::Find`](super::Question) into findings, as written.
    pub(super) fn parse(answer: &str) -> Vec<Finding> {
        let mut out = Vec::new();
        for raw in answer.lines() {
            let line = raw.trim().trim_start_matches(['-', '*', ' ']);
            let rest = line
                .strip_prefix('L')
                .or_else(|| line.strip_prefix("Line "))
                .or_else(|| line.strip_prefix("line "))
                .unwrap_or(line);
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let Ok(number) = digits.parse::<u32>() else {
                continue;
            };
            let after = rest[digits.len()..].trim_start();
            let Some(after) = after
                .strip_prefix(':')
                .or_else(|| after.strip_prefix('.'))
                .or_else(|| after.strip_prefix(')'))
                .or_else(|| after.strip_prefix(" -"))
            else {
                continue;
            };
            let after = after.trim();
            let (quote, text) = match after.strip_prefix('`') {
                Some(q) => match q.find('`') {
                    Some(end) => (Some(q[..end].to_string()), q[end + 1..].trim()),
                    None => (None, after),
                },
                None => (None, after),
            };
            let text = text
                .trim_start_matches(['-', ':', '–', ' '])
                .trim_start_matches('<')
                .trim_end_matches('>')
                .trim();
            out.push(Finding {
                line: number,
                quote,
                text: text.to_string(),
            });
        }
        out
    }

    fn squeeze(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Whether a finding only says that the line is fine, which a model files
    /// as a finding anyway.
    fn says_fine(lower: &str) -> bool {
        [
            "not a bug",
            "not a real bug",
            "is correct",
            "is fine",
            "no issue",
            "no bug",
            "lgtm",
        ]
        .iter()
        .any(|words| lower.contains(words))
    }

    /// Keep the findings that hold up against the piece: an added line, the
    /// quoted code on it, something said that is not the code again or a
    /// change to nothing.
    pub(super) fn checked(findings: Vec<Finding>, piece: &Piece) -> Vec<Finding> {
        let mut out: Vec<Finding> = Vec::new();
        for f in findings {
            let Some(line) = piece.added_line(f.line) else {
                continue;
            };
            let Some(quote) = f.quote.as_deref().map(Self::squeeze) else {
                continue;
            };
            let code = Self::squeeze(line.text());
            if quote.chars().count() < 4.min(code.chars().count()) || !code.contains(&quote) {
                continue;
            }
            let text = f.text.trim();
            let lower = text.to_lowercase();
            if text.chars().count() < 12 || Self::says_fine(&lower) {
                continue;
            }
            // "should be `x`" where x is the line as it is: no change at all.
            if let Some(start) = text.find('`') {
                if let Some(len) = text[start + 1..].find('`') {
                    let proposed = Self::squeeze(&text[start + 1..start + 1 + len]);
                    if proposed == quote || proposed == code {
                        continue;
                    }
                }
            }
            if out.iter().any(|o| o.line == f.line) {
                continue;
            }
            out.push(Finding {
                text: text.to_string(),
                ..f
            });
        }
        out.truncate(3);
        out
    }
}
