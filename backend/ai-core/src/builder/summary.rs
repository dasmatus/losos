//! The one line that says what was made.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::Limit;

/// Keeps a summary short and on one line.
pub struct Summary;

impl Summary {
    /// `raw` on one line of at most [`Limit::SummaryChars`], or `None` when
    /// there is nothing in it.
    #[must_use]
    pub fn clean(raw: &str) -> Option<String> {
        let text: String = raw
            .chars()
            .map(|letter| if letter.is_control() { ' ' } else { letter })
            .collect();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            return None;
        }
        let most = Limit::SummaryChars.value();
        if text.chars().count() <= most {
            return Some(text);
        }
        let cut: String = text.chars().take(most - 1).collect();
        Some(format!("{}…", cut.trim_end()))
    }
}
