//! A sentence the model wrote about a change, made fit to show.

use alloc::string::String;

/// One sentence of the model's.
pub(super) struct Sentence;

impl Sentence {
    /// The model's one-sentence description, tidied; `None` when it wrote
    /// something else.
    pub(super) fn clean(answer: &str, max_chars: usize) -> Option<String> {
        let first = answer.lines().map(str::trim).find(|l| !l.is_empty())?;
        if first.starts_with("```") {
            return None;
        }
        let text = first.trim_matches(['"', '*', '`']).trim();
        let text = text.strip_prefix("Summary:").unwrap_or(text).trim();
        if text.is_empty() || text.contains("```") {
            return None;
        }
        let mut out: String = text.chars().take(max_chars).collect();
        if out.chars().count() < text.chars().count() {
            if let Some(cut) = out.rfind(' ') {
                out.truncate(cut);
            }
            out.push('…');
        }
        Some(out)
    }
}
