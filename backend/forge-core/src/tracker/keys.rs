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
mod tests;
