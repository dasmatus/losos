//! A search's words, and where they are in the text.

use super::MAX_TERMS;

/// A search's words, and where they are in the text.
pub(crate) struct Marks;

impl Marks {
    /// The words a query searches for: split on whitespace, and only those with
    /// a letter or digit in them, since punctuation alone matches nothing useful.
    pub(crate) fn terms(query: &str) -> Vec<String> {
        query
            .split_whitespace()
            .filter(|w| w.chars().any(char::is_alphanumeric))
            .take(MAX_TERMS)
            .map(|w| w.chars().take(64).collect())
            .collect()
    }

    /// Split a string marked with STX/ETX around each match (what the index
    /// writes) into alternating runs.
    pub(crate) fn split_marked(marked: &str) -> Vec<String> {
        let mut runs = vec![String::new()];
        for c in marked.chars() {
            match c {
                '\u{2}' if runs.len() % 2 == 1 => runs.push(String::new()),
                '\u{3}' if runs.len() % 2 == 0 => runs.push(String::new()),
                '\u{2}' | '\u{3}' => {}
                c => runs.last_mut().expect("never empty").push(c),
            }
        }
        if runs.len() > 1 && runs.last().is_some_and(String::is_empty) {
            runs.pop();
        }
        runs
    }
}
