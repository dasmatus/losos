//! A Rust range that runs one step past a length.

use alloc::string::String;

use super::{Code, Lead};

/// The check for `..=` up to a length.
pub(super) struct RustRange;

impl RustRange {
    /// `0..=v.len()`: one step past the last item.
    pub(super) fn check(number: u32, text: &str) -> Option<Lead> {
        let code = Code::part(text, "Rust");
        let at = code.find("..=")?;
        let bound: String = code[at + 3..]
            .chars()
            .take_while(|c| !matches!(c, '{' | ';' | ']'))
            .collect();
        if !bound.contains("len()") {
            return None;
        }
        let mut found = Lead::new(
            number,
            "range-end",
            "The range `..=` includes its end, and the end here is a length, so the last step is one past the last item and indexing with it panics. Use `..` instead.",
        );
        found.suggestion = Some(code.replacen("..=", "..", 1));
        Some(found)
    }
}
