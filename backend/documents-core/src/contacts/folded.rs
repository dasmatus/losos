//! Text folded for matching, and how well it matches.

use alloc::string::String;
use core::fmt;

/// Lower case, with the accents of Latin letters taken off, so "stefan"
/// finds "Štefan".
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Folded(String);

impl Folded {
    #[must_use]
    pub fn of(text: &str) -> Folded {
        Folded(
            text.chars()
                .flat_map(char::to_lowercase)
                .map(Self::plain)
                .collect(),
        )
    }

    fn plain(letter: char) -> char {
        match letter {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'č' | 'ć' | 'ç' => 'c',
            'ď' => 'd',
            'é' | 'è' | 'ê' | 'ë' | 'ě' | 'ē' | 'ę' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ľ' | 'ĺ' | 'ł' => 'l',
            'ň' | 'ñ' | 'ń' => 'n',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ő' | 'ø' => 'o',
            'ř' | 'ŕ' => 'r',
            'š' | 'ś' | 'ş' | 'ß' => 's',
            'ť' | 'ţ' => 't',
            'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ž' | 'ź' | 'ż' => 'z',
            other => other,
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How well this query matches `fields`: 0 for the start of the first
    /// field (the name), 1 for the start of a word or of another field, 2
    /// for anywhere, `None` for no match.
    #[must_use]
    pub fn rank(&self, fields: &[&str]) -> Option<u8> {
        if self.is_empty() {
            return Some(2);
        }
        fields
            .iter()
            .enumerate()
            .filter_map(|(i, field)| {
                let Folded(field) = Folded::of(field);
                let at = field.find(&self.0)?;
                Some(if at == 0 && i == 0 {
                    0
                } else if at == 0 || field[..at].ends_with([' ', '.', '-', '@', ':']) {
                    1
                } else {
                    2
                })
            })
            .min()
    }
}

impl fmt::Display for Folded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
