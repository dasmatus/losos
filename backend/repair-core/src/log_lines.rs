//! The few log lines a repair needs, with everything taken out that could
//! be about a person.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use losos_ai_core::tag::PlainText;

use super::Veil;

/// How much of a log is sent.
#[derive(Debug, Clone, Copy)]
enum Most {
    /// Lines that speak of an error.
    Lines = 40,
    /// Lines when none does.
    Quiet = 10,
    LineChars = 300,
}

/// A service's log as it came.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(text), new)]
pub struct LogLines<'a>(&'a str);

impl LogLines<'_> {
    /// The lines to send, oldest first. `redact` is the box's own redactor,
    /// which runs after the service's own values are hidden.
    pub fn cleaned(self, veil: &Veil, redact: &dyn Fn(&str) -> String) -> String {
        let all: Vec<&str> = self
            .0
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect();
        let mut picked: Vec<&str> = all
            .iter()
            .copied()
            .filter(|line| Self::speaks_of_error(line))
            .collect();
        let most = if picked.is_empty() {
            picked = all;
            Most::Quiet as usize
        } else {
            Most::Lines as usize
        };
        let mut lines: Vec<String> = Vec::new();
        for line in picked.iter().rev() {
            let line = PlainText::new(line).bounded(Most::LineChars as usize);
            let line = Self::masked(&redact(&veil.over(&line)));
            if !lines.contains(&line) {
                lines.push(line);
            }
            if lines.len() == most {
                break;
            }
        }
        lines.reverse();
        lines.join("\n")
    }

    fn speaks_of_error(line: &str) -> bool {
        let line = line.to_ascii_lowercase();
        [
            "error",
            "fatal",
            "fail",
            "denied",
            "refused",
            "cannot",
            "can't",
            "could not",
            "unable",
            "missing",
            "invalid",
            "not found",
            "no such",
            "required",
            "must ",
            "exit",
            "permission",
            "unhealthy",
            "panic",
            "exception",
            "timeout",
            "timed out",
            "unknown",
            "not specified",
            "not set",
            "not permitted",
            "already in use",
            "unsupported",
        ]
        .iter()
        .any(|word| line.contains(word))
    }

    /// The line word by word: addresses, long codes, paths of files and
    /// quoted names go. Placeholders stay as they are.
    fn masked(line: &str) -> String {
        let mut out = String::new();
        let mut quoted: Option<char> = None;
        for word in line.split_inclusive(char::is_whitespace) {
            let text = word.trim_end();
            let gap = &word[text.len()..];
            let bare = text.trim_matches(['"', '\'', '`', ',', ';', '.', ':', '(', ')', '[', ']']);
            let opened = quoted.or_else(|| {
                text.trim_start_matches(['(', '['])
                    .chars()
                    .next()
                    .filter(|letter| matches!(letter, '"' | '\'' | '`'))
            });
            let is_quote = opened.is_some();
            if Self::is_telling(bare) || (is_quote && !Self::is_known(bare)) {
                out.push_str("[hidden]");
            } else {
                out.push_str(text);
            }
            out.push_str(gap);
            quoted = opened.filter(|quote| {
                let rest = if quoted.is_some() {
                    text
                } else {
                    text.trim_start_matches(['(', '[']).get(1..).unwrap_or("")
                };
                !rest.contains(*quote)
            });
        }
        out
    }

    /// Words that point at someone or something of theirs.
    fn is_telling(word: &str) -> bool {
        let is_code = word.len() >= 20
            && word.chars().all(|letter| {
                letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '=' | '+' | '/')
            })
            && word.chars().any(|letter| letter.is_ascii_digit());
        let is_address = word.split([':', '/']).any(|part| {
            let numbers: Vec<&str> = part.split('.').collect();
            numbers.len() == 4
                && numbers.iter().all(|number| number.parse::<u8>().is_ok())
                && !matches!(part, "127.0.0.1" | "0.0.0.0")
        });
        let is_deep_path = word.starts_with('/') && word.split('/').count() > 5;
        let is_home = ["/home/", "/Users/", "/root/"]
            .iter()
            .any(|start| word.starts_with(start));
        word.contains('@') || is_code || is_address || is_deep_path || is_home
    }

    /// What may stay inside quotes: a placeholder, an alias, a setting's
    /// name, a flag or a short system path.
    fn is_known(word: &str) -> bool {
        let is_setting = word.len() > 2
            && word.chars().all(|letter| {
                letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == '_'
            });
        let is_alias = ["<value-", "service-", "volume-", "--"]
            .iter()
            .any(|start| word.starts_with(start));
        let is_path = ["/var/", "/etc/", "/usr/", "/run/", "/bin/", "/tmp"]
            .iter()
            .any(|start| word.starts_with(start));
        word.is_empty() || is_setting || is_alias || is_path
    }

    /// One line, such as the box's own word on the failure.
    #[must_use]
    pub fn line(self, veil: &Veil, redact: &dyn Fn(&str) -> String) -> String {
        let line = PlainText::new(self.0).bounded(Most::LineChars as usize);
        Self::masked(&redact(&veil.over(&line.replace('\n', " "))))
            .trim()
            .to_owned()
    }
}
