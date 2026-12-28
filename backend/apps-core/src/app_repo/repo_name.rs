//! What an app's repository is called.

use alloc::{
    format,
    string::{String, ToString},
};

/// The longest name, before the prefix and a `-2` for a name in use.
pub(super) enum Limit {
    Letters,
}

impl Limit {
    pub(super) fn most(&self) -> usize {
        match self {
            Self::Letters => 40,
        }
    }
}

/// The name of an app's repository on LosOS Repos.
pub struct RepoName;

impl RepoName {
    /// `app-<name>`, lower case, with anything but letters and digits as one
    /// dash, made unique against `taken` (the owner's repository names) with
    /// `-2`, `-3`, … The prefix keeps an app from taking a name the owner
    /// might give a project of their own.
    #[must_use]
    pub fn of(app_name: &str, taken: &[String]) -> String {
        let slug = Self::slug(app_name);
        let base = if slug.is_empty() {
            "app".to_string()
        } else {
            format!("app-{slug}")
        };
        let free = |name: &str| !taken.iter().any(|other| other.eq_ignore_ascii_case(name));
        let mut name = base.clone();
        let mut number = 1;
        while !free(&name) {
            number += 1;
            name = format!("{base}-{number}");
        }
        name
    }

    fn slug(app_name: &str) -> String {
        let mut slug = String::new();
        let letters = app_name.chars().flat_map(char::to_lowercase);
        for letter in letters.map(Self::plain) {
            if letter.is_ascii_alphanumeric() {
                slug.push(letter);
            } else if !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
            if slug.len() >= Limit::Letters.most() {
                break;
            }
        }
        slug.trim_end_matches('-').to_string()
    }

    /// The plain letter under the accented ones Slovak, Czech and German
    /// write, so "Účty" is `app-ucty` rather than `app-ty`.
    fn plain(letter: char) -> char {
        match letter {
            'á' | 'ä' | 'à' | 'â' => 'a',
            'č' | 'ç' => 'c',
            'ď' => 'd',
            'é' | 'ě' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'î' | 'ï' => 'i',
            'ĺ' | 'ľ' => 'l',
            'ň' | 'ñ' => 'n',
            'ó' | 'ô' | 'ö' | 'ò' => 'o',
            'ŕ' | 'ř' => 'r',
            'š' | 'ß' => 's',
            'ť' => 't',
            'ú' | 'ů' | 'ü' | 'ù' | 'û' => 'u',
            'ý' | 'ÿ' => 'y',
            'ž' => 'z',
            other => other,
        }
    }
}
