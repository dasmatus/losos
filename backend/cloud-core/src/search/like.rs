//! SQL's LIKE.

use alloc::vec::Vec;

/// A pattern with `%` for any text and `_` for any one character,
/// case-insensitive.
pub struct Like;

impl Like {
    fn folded(text: &str) -> Vec<char> {
        text.chars().flat_map(char::to_lowercase).collect()
    }

    /// The usual wildcard walk: on a mismatch it goes back to the last `%`
    /// and lets it take one more character, never further back, so a
    /// pattern of many `%` costs at most pattern times text steps rather
    /// than exponential time.
    #[must_use]
    pub fn matches(pattern: &str, text: &str) -> bool {
        let pattern = Self::folded(pattern);
        let text = Self::folded(text);
        let (mut at_pattern, mut at_text) = (0, 0);
        // The last `%` seen, and where in the text it started matching.
        let mut star: Option<(usize, usize)> = None;
        while at_text < text.len() {
            match pattern.get(at_pattern) {
                Some('%') => {
                    star = Some((at_pattern, at_text));
                    at_pattern += 1;
                }
                Some(&letter) if letter == '_' || letter == text[at_text] => {
                    at_pattern += 1;
                    at_text += 1;
                }
                _ => match star {
                    Some((percent, start)) => {
                        at_pattern = percent + 1;
                        at_text = start + 1;
                        star = Some((percent, start + 1));
                    }
                    None => return false,
                },
            }
        }
        pattern[at_pattern..].iter().all(|letter| *letter == '%')
    }
}

#[cfg(test)]
mod tests;
