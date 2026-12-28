//! A shell line read as the shell would: what is quoted, and the words.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The quoting of a shell line.
pub(super) struct ShellWords;

impl ShellWords {
    /// The names of `$x` and `${x}` that stand outside double and single
    /// quotes.
    pub(super) fn unquoted_variables(code: &str) -> Vec<String> {
        let mut out = Vec::new();
        let chars: Vec<char> = code.chars().collect();
        let (mut single, mut double) = (false, false);
        let mut i = 0;
        while i < chars.len() {
            match chars[i] {
                '\\' => i += 1,
                '\'' if !double => single = !single,
                '"' if !single => double = !double,
                '#' if !single && !double && (i == 0 || chars[i - 1].is_whitespace()) => break,
                '$' if !single && !double => {
                    if let Some((name, len)) = Self::variable_at(&chars[i + 1..]) {
                        if !out.contains(&name) {
                            out.push(name);
                        }
                        i += len;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        out
    }

    /// The variable after a `$`: its name and how many characters it takes.
    /// `$(` and `$((` are commands, not variables.
    fn variable_at(rest: &[char]) -> Option<(String, usize)> {
        match rest.first()? {
            '{' => {
                let end = rest.iter().position(|c| *c == '}')?;
                let name: String = rest[1..end].iter().collect();
                let plain: String = name
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                (!plain.is_empty()).then_some((plain, end + 1))
            }
            c if c.is_alphabetic() || *c == '_' => {
                let name: String = rest
                    .iter()
                    .take_while(|c| c.is_alphanumeric() || **c == '_')
                    .collect();
                let len = name.chars().count();
                Some((name, len))
            }
            c if c.is_ascii_digit() || *c == '@' || *c == '*' => Some((c.to_string(), 1)),
            _ => None,
        }
    }

    /// The line with every word that holds an unquoted variable in double
    /// quotes.
    pub(super) fn quote_variables(code: &str) -> String {
        let lead_ws: String = code.chars().take_while(|c| c.is_whitespace()).collect();
        let words = Self::split(code.trim_start());
        let quoted: Vec<String> = words
            .into_iter()
            .map(|w| {
                if !Self::unquoted_variables(&w).is_empty() && !w.contains('"') && !w.contains('\'')
                {
                    format!("\"{w}\"")
                } else {
                    w
                }
            })
            .collect();
        format!("{lead_ws}{}", quoted.join(" "))
    }

    /// Words split at blanks outside quotes, kept as written.
    fn split(code: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut word = String::new();
        let (mut single, mut double) = (false, false);
        for c in code.chars() {
            match c {
                '\'' if !double => single = !single,
                '"' if !single => double = !double,
                c if c.is_whitespace() && !single && !double => {
                    if !word.is_empty() {
                        out.push(core::mem::take(&mut word));
                    }
                    continue;
                }
                _ => {}
            }
            word.push(c);
        }
        if !word.is_empty() {
            out.push(word);
        }
        out
    }
}
