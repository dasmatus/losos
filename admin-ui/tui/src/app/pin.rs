//! A certificate pin as the app compares it.

/// Certificate pins, compared the way a person writes them.
pub struct Pin;

impl Pin {
    /// Two spellings of one certificate SHA-256: spacing, colons and case aside.
    #[must_use]
    pub fn same(left: &str, right: &str) -> bool {
        let clean = |text: &str| {
            text.chars()
                .filter(char::is_ascii_hexdigit)
                .collect::<String>()
                .to_ascii_lowercase()
        };
        let (left, right) = (clean(left), clean(right));
        !left.is_empty() && left == right
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_compare_without_spacing_or_case() {
        assert!(Pin::same("ABCD 0123", "abcd0123"));
        assert!(!Pin::same("", ""));
        assert!(!Pin::same("abcd", "abce"));
    }
}
