//! What one rule asks of a password.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_people_core::password::Secret;
use serde::{Deserialize, Serialize};

use super::elements::Elements;
use super::limits::Limit;
use super::roman::Roman;
use super::tally::Tally;
use super::words::{Calendar, Moon, Words};
use super::Setting;

/// A kind of character, as [`Secret::chosen`] sorts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Class {
    Lower,
    Upper,
    Digit,
    /// Not a letter, a digit or whitespace, in any script.
    Symbol,
}

impl Class {
    pub(super) fn holds(self, letter: char) -> bool {
        match self {
            Class::Lower => letter.is_lowercase(),
            Class::Upper => letter.is_uppercase(),
            Class::Digit => letter.is_numeric(),
            Class::Symbol => Secret::is_symbol(letter),
        }
    }

    fn noun(self) -> &'static str {
        match self {
            Class::Lower => "lower-case letters",
            Class::Upper => "upper-case letters",
            Class::Digit => "digits",
            Class::Symbol => "symbols",
        }
    }
}

/// One check, with what it needs to know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Check {
    /// At least `min` characters.
    Length { min: u32 },
    /// At least `min` characters of one kind.
    Count { of: Class, min: u32 },
    /// The words of `any`, whatever their case, `times` times in all.
    Contains { any: Vec<String>, times: u32 },
    /// None of the words, whatever their case.
    Avoids { any: Vec<String> },
    /// Not the person's own sign-in name.
    AvoidsName {},
    /// The digits 0 to 9 add up to `total`.
    DigitSum { total: u32 },
    /// The name of a month in English, Slovak or German.
    Month {},
    /// An upper-case Roman numeral.
    Roman {},
    /// Every Roman numeral, multiplied together, is `total`.
    RomanProduct { total: u32 },
    /// A chemical element with a two-letter symbol.
    Element {},
    /// The atomic numbers of every element in it add up to `total`.
    ElementSum { total: u32 },
    /// Four digits in a row that name a leap year.
    LeapYear {},
    /// The moon as it looks today, as an emoji.
    MoonPhase {},
    /// Its own number of characters, written out in digits.
    OwnLength {},
    /// A prime number of characters.
    PrimeLength {},
    /// A regular expression that matches somewhere in it.
    Pattern { regex: String },
}

impl Check {
    pub(super) fn validate(&self) -> Result<(), String> {
        match self {
            Check::Length { min } | Check::Count { min, .. } => {
                Limit::Characters.holds(*min, "how many characters a rule asks for")
            }
            Check::Contains { any, times } => {
                Limit::Characters.holds(*times, "how many times a rule asks for a word")?;
                Words::new(any).validate()
            }
            Check::Avoids { any } => Words::new(any).validate(),
            Check::DigitSum { total }
            | Check::RomanProduct { total }
            | Check::ElementSum { total } => Limit::Total.holds(*total, "a rule's total"),
            Check::Pattern { regex } => Self::compile(regex).map(|_| ()),
            _ => Ok(()),
        }
    }

    fn compile(regex: &str) -> Result<regex::Regex, String> {
        if regex.is_empty() || regex.chars().count() > Limit::PatternChars.size() {
            return Err(format!(
                "a pattern is 1 to {} characters",
                Limit::PatternChars.size()
            ));
        }
        regex::Regex::new(regex)
            .map_err(|why| format!("that pattern is not a regular expression: {why}"))
    }

    /// Whether the answer depends on whose password it is.
    pub(super) fn is_personal(&self) -> bool {
        matches!(self, Check::AvoidsName {})
    }

    pub(super) fn met(&self, password: &str, setting: Setting<'_>) -> bool {
        let tally = Tally::new(password);
        match self {
            Check::Length { min } => tally.characters() >= *min,
            Check::Count { of, min } => tally.count(|letter| of.holds(letter)) >= *min,
            Check::Contains { any, times } => Words::new(any).found(password) >= *times as usize,
            Check::Avoids { any } => Words::new(any).found(password) == 0,
            Check::AvoidsName {} => {
                setting.name.is_empty() || Words::new(&[setting.name]).found(password) == 0
            }
            Check::DigitSum { total } => tally.digit_sum() == *total,
            Check::Month {} => Calendar::names_a_month(password),
            Check::Roman {} => Roman::numerals(password).next().is_some(),
            Check::RomanProduct { total } => Roman::product(password) == Some(u64::from(*total)),
            Check::Element {} => Elements::in_text(password).any(|symbol| symbol.len() == 2),
            Check::ElementSum { total } => Elements::sum(password) == *total,
            Check::LeapYear {} => tally.has_leap_year(),
            Check::MoonPhase {} => Moon::shows(password, setting.now),
            Check::OwnLength {} => password.contains(&tally.characters().to_string()),
            Check::PrimeLength {} => tally.has_prime_length(),
            Check::Pattern { regex } => {
                Self::compile(regex).is_ok_and(|pattern| pattern.is_match(password))
            }
        }
    }

    pub(super) fn sentence(&self) -> String {
        match self {
            Check::Length { min } => format!("password must be at least {min} characters"),
            Check::Count { of, min } => {
                format!("password must contain at least {min} {}", of.noun())
            }
            Check::Contains { any, times: 1 } => {
                format!("password must contain one of: {}", any.join(", "))
            }
            Check::Contains { any, times } => {
                format!("password must contain {times} of: {}", any.join(", "))
            }
            Check::Avoids { any } => {
                format!("password must not contain any of: {}", any.join(", "))
            }
            Check::AvoidsName {} => "password must not contain the sign-in name".to_string(),
            Check::DigitSum { total } => {
                format!("the digits in the password must add up to {total}")
            }
            Check::Month {} => "password must contain the name of a month".to_string(),
            Check::Roman {} => "password must contain a Roman numeral".to_string(),
            Check::RomanProduct { total } => {
                format!("the Roman numerals in the password must multiply to {total}")
            }
            Check::Element {} => {
                "password must contain a two-letter symbol of a chemical element".to_string()
            }
            Check::ElementSum { total } => {
                format!("the atomic numbers of the elements in the password must add up to {total}")
            }
            Check::LeapYear {} => "password must contain a leap year".to_string(),
            Check::MoonPhase {} => "password must contain today's moon as an emoji".to_string(),
            Check::OwnLength {} => "password must contain its own length".to_string(),
            Check::PrimeLength {} => {
                "the number of characters in the password must be prime".to_string()
            }
            Check::Pattern { regex } => format!("password must match the pattern {regex}"),
        }
    }
}
