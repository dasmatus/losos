//! A terminal's output as a person reads it.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

/// What a program drew on a terminal, as `script` kept it.
pub struct Terminal;

impl Terminal {
    /// The output as lines: colours and cursor moves out, and of a line a
    /// progress bar redrew, the last drawing.
    #[must_use]
    pub fn lines(raw: &str) -> Vec<String> {
        let mut out: Vec<String> = raw
            .split('\n')
            .map(|line| Self::last_drawing(line).trim_end().to_owned())
            .filter(|text| !Self::is_script_note(text))
            .collect();
        while out.last().is_some_and(String::is_empty) {
            out.pop();
        }
        out
    }

    fn last_drawing(line: &str) -> String {
        let mut text = String::with_capacity(line.len());
        let mut chars = line.chars().peekable();
        while let Some(letter) = chars.next() {
            match letter {
                // CSI: ESC [ … final byte in @..~; anything else, one more.
                '\u{1b}' => {
                    if chars.next() == Some('[') {
                        let _ = chars.find(|last| ('@'..='~').contains(last));
                    }
                }
                '\r' => {
                    if chars.peek().is_some() {
                        text.clear();
                    }
                }
                other if other.is_control() && other != '\t' => {}
                other => text.push(other),
            }
        }
        text
    }

    /// The text a terminal is left with after a line's carriage returns,
    /// without the notes `script` writes around a command.
    #[must_use]
    pub fn last_drawn(line: &str) -> &str {
        line.rsplit('\r')
            .find(|part| !part.is_empty())
            .filter(|text| !Self::is_script_note(text))
            .unwrap_or_default()
    }

    fn is_script_note(text: &str) -> bool {
        text.starts_with("Script started on ") || text.starts_with("Script done on ")
    }
}

#[cfg(test)]
mod tests;
