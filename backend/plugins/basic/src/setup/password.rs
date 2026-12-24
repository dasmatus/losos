//! The rules the first password and the sign-in name are held to, as
//! screens/wizard/api.ts and claim.ts state them. lososd holds them too.

use alloc::{format, string::String};
use losos_page::i18n::Messages;

/// The shortest and the longest password.
pub(crate) enum Length {
    MinChars = 12,
    MaxBytes = 256,
}

/// The four rules under the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rule {
    Length,
    Cases,
    Digit,
    Symbol,
}

impl Rule {
    pub(crate) fn all() -> [Rule; 4] {
        [Rule::Length, Rule::Cases, Rule::Digit, Rule::Symbol]
    }

    pub(crate) fn code(self) -> &'static str {
        match self {
            Rule::Length => "length",
            Rule::Cases => "cases",
            Rule::Digit => "digit",
            Rule::Symbol => "symbol",
        }
    }
}

pub(crate) struct Password<'a>(pub(crate) &'a str);

impl Password<'_> {
    /// All four rules as an `<input pattern>`, by which the page ticks them.
    pub(crate) fn pattern() -> String {
        format!(
            r"(?=.*\p{{Ll}})(?=.*\p{{Lu}})(?=.*\p{{N}})(?=.*[^\p{{L}}\p{{N}}\s]).{{{},{}}}",
            Length::MinChars as usize,
            Length::MaxBytes as usize
        )
    }

    /// What is wrong with it, in words the owner can act on.
    pub(crate) fn problem(&self, messages: &Messages) -> Option<String> {
        let text = self.0;
        let count = text.chars().count();
        let min = Length::MinChars as usize;
        if count < min {
            let vars = [("min", min.into()), ("count", count.into())];
            return Some(messages.tv("wizard.password.tooShort", &vars));
        }
        let symbol = |found: char| !found.is_alphanumeric() && !found.is_whitespace();
        let faults = [
            (text.len() > Length::MaxBytes as usize, "tooLong"),
            (text.chars().any(char::is_control), "control"),
            (!text.chars().any(char::is_lowercase), "noLower"),
            (!text.chars().any(char::is_uppercase), "noUpper"),
            (!text.chars().any(char::is_numeric), "noDigit"),
            (!text.chars().any(symbol), "noSymbol"),
        ];
        faults
            .iter()
            .find(|(wrong, _)| *wrong)
            .map(|(_, key)| messages.t(&format!("wizard.password.{key}")))
    }

    /// `^[a-z][a-z0-9._-]{0,31}$`.
    pub(crate) fn name_fits(name: &str) -> bool {
        name.len() <= 32
            && name.starts_with(|first: char| first.is_ascii_lowercase())
            && name.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use losos_page::i18n::Locale;

    #[test]
    fn the_first_broken_rule_is_named() {
        let messages = Messages::from_pairs(Locale::En, &[]);
        let problem = |text: &str| Password(text).problem(&messages);
        assert_eq!(problem("Correct-Horse-9"), None);
        assert_eq!(problem("Žltý-kôň-na-9"), None);
        for (text, key) in [
            ("Short-1", "tooShort"),
            ("CORRECT-HORSE-9", "noLower"),
            ("correct-horse-9", "noUpper"),
            ("Correct-Horse-x", "noDigit"),
            ("Correct Horse 9", "noSymbol"),
            ("Correct-\nHorse-9", "control"),
        ] {
            assert_eq!(problem(text), Some(format!("wizard.password.{key}")));
        }
        assert!(problem(&"Aa1-".repeat(80)).is_some_and(|text| text.ends_with("tooLong")));
    }

    #[test]
    fn names_are_lower_case_and_short() {
        assert!(Password::name_fits("matus.2-x_y"));
        for bad in ["", "Matus", "9a", "ma tus", "ž", &"a".repeat(33)] {
            assert!(!Password::name_fits(bad), "{bad}");
        }
    }
}
