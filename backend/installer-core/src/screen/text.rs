//! Text cut and spelled for the panel.

use super::Row;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Text as the panel shows it.
pub(super) struct Text;

impl Text {
    /// Characters per row of wrapped text. The panel grows to fit its widest
    /// row, up to the screen's width; this keeps it well inside that at the
    /// theme's type size.
    fn width() -> usize {
        64
    }

    /// `text` as rows of the panel's width, each made by `row`.
    pub(super) fn rows(text: &str, row: fn(String) -> Row) -> impl Iterator<Item = Row> {
        Self::wrap(text, Self::width()).into_iter().map(row)
    }

    /// Break `text` into lines of at most `width` characters at spaces, so a
    /// long error fits the panel. A word longer than a line gets a line of
    /// its own.
    fn wrap(text: &str, width: usize) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
                lines.push(core::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    // The installer's errors are written for its log, lower case and bare.
    // A failed command's error opens with the command line itself
    // (`disko … failed (exit status: 1)`), and a program's name keeps its
    // own spelling: "Disko" and "Nixos-install" are not commands.
    /// An error as the panel shows it: a capital first letter and a full stop.
    pub(super) fn sentence(error: &str) -> String {
        let error = error.trim();
        if error.is_empty() {
            return String::new();
        }
        let opens_with_command = error
            .find(" failed (")
            .is_some_and(|at| !error[..at].contains([':', ';', '\n']));
        let mut out = if opens_with_command {
            error.to_string()
        } else {
            let mut chars = error.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        };
        if !out.ends_with(['.', '!', '?']) {
            out.push('.');
        }
        out
    }
}

#[cfg(test)]
mod tests;
