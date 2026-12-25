//! The keys issues and projects go by: `LOS-12`, `LOS`.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// How a key is written, read and made up.
pub struct Keys;

impl Keys {
    /// `LOS-12`.
    #[must_use]
    pub fn of(project_key: &str, number: i64) -> String {
        format!("{project_key}-{number}")
    }

    /// `LOS-12` taken apart, upper-cased: `("LOS", 12)`.
    #[must_use]
    pub fn parse(text: &str) -> Option<(String, i64)> {
        let (key, number) = text.trim().rsplit_once('-')?;
        let key = key.to_ascii_uppercase();
        if !Self::is_project(&key) {
            return None;
        }
        let number: i64 = number.parse().ok()?;
        (number > 0).then_some((key, number))
    }

    /// Two to six letters or digits, a letter first.
    #[must_use]
    pub fn is_project(key: &str) -> bool {
        (2..=6).contains(&key.len())
            && key.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            && key
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    }

    /// A key for a project of this name: the initials of its words when it
    /// has two or more, its first three letters otherwise, upper case. The
    /// caller makes it unique.
    #[must_use]
    pub fn for_name(name: &str) -> String {
        let mut words = Self::words(name);
        words.retain(|w| w.chars().next().is_some_and(|c| c.is_ascii_alphabetic()));
        let key: String = if words.len() >= 2 {
            words
                .iter()
                .take(4)
                .filter_map(|w| w.chars().next())
                .collect()
        } else {
            words
                .first()
                .map_or_default(|w| w.chars().take(3).collect())
        };
        if Self::is_project(&key) {
            key
        } else if key.len() == 1 {
            format!("{key}X")
        } else {
            "ISS".to_string()
        }
    }

    /// The words of a name, upper case.
    fn words(name: &str) -> Vec<String> {
        let mut words: Vec<String> = Vec::new();
        let mut word = String::new();
        let mut prev_lower = false;
        for ch in name.chars() {
            if ch.is_ascii_alphanumeric() {
                // `myProject` is two words.
                if ch.is_ascii_uppercase() && prev_lower && !word.is_empty() {
                    words.push(core::mem::take(&mut word));
                }
                prev_lower = ch.is_ascii_lowercase();
                word.push(ch.to_ascii_uppercase());
            } else {
                prev_lower = false;
                if !word.is_empty() {
                    words.push(core::mem::take(&mut word));
                }
            }
        }
        if !word.is_empty() {
            words.push(word);
        }
        words
    }

    /// The keys to try, in order, when a project already has `want`: its
    /// first five characters with a number after them.
    pub fn near(want: &str) -> impl Iterator<Item = String> {
        let stem: String = want.chars().take(5).collect();
        (2..100)
            .map(move |n| format!("{stem}{n}"))
            .filter(|key| Self::is_project(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_come_from_names() {
        assert_eq!(Keys::for_name("losos"), "LOS");
        assert_eq!(Keys::for_name("losos-config"), "LC");
        assert_eq!(Keys::for_name("Backup scripts for the box"), "BSFT");
        assert_eq!(Keys::for_name("myProject"), "MP");
        assert_eq!(Keys::for_name("x"), "XX");
        assert_eq!(Keys::for_name("42"), "ISS");
        assert_eq!(Keys::for_name("Zahrada"), "ZAH");
    }

    #[test]
    fn keys_parse() {
        assert_eq!(Keys::parse("LOS-12"), Some(("LOS".into(), 12)));
        assert_eq!(Keys::parse("los-3"), Some(("LOS".into(), 3)));
        assert_eq!(Keys::parse("LOS-0"), None);
        assert_eq!(Keys::parse("L-1"), None);
        assert_eq!(Keys::parse("LOS12"), None);
        assert_eq!(Keys::parse("1AB-2"), None);
    }

    #[test]
    fn a_taken_key_gets_a_number_that_still_fits() {
        let near: Vec<String> = Keys::near("LOS").collect();
        assert_eq!((near[0].as_str(), near.len()), ("LOS2", 98));
        let long: Vec<String> = Keys::near("ABCDEF").collect();
        assert_eq!(long.first().map(String::as_str), Some("ABCDE2"));
        assert_eq!(long.last().map(String::as_str), Some("ABCDE9"));
    }
}
