//! Rules a box kept as data, before it had the language. They are read as
//! the same rules written in it, so an update changes no password.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde::Deserialize;

use crate::examples::Example;
use crate::limits::Limit;
use crate::rules::PasswordRules;
use crate::text::Quoted;

/// `password-rules.json` as any version of a box wrote it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Kept {
    #[serde(default)]
    script: Option<String>,
    #[serde(default)]
    rules: Option<Vec<Rule>>,
}

impl From<Kept> for PasswordRules {
    fn from(kept: Kept) -> PasswordRules {
        let old = kept.rules.unwrap_or_default();
        let written: Vec<String> = old.iter().map(Rule::script).collect();
        PasswordRules::new(kept.script.unwrap_or_else(|| written.join("\n")))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    #[serde(default)]
    label: Option<String>,
    check: Check,
}

impl Rule {
    fn script(&self) -> String {
        let own = self.label.as_deref().filter(|label| !label.is_empty());
        let says = own.map_or_else(|| self.check.says(), ToString::to_string);
        self.check.script(&Self::fitting(&says))
    }

    /// A sentence the language takes: one line, and cut where it is too long.
    fn fitting(says: &str) -> String {
        let line = says.replace(char::is_control, " ");
        let most = Limit::SentenceChars.size();
        if line.chars().count() <= most {
            return line;
        }
        let start: String = line.chars().take(most - 1).collect();
        format!("{}…", start.trim_end())
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Class {
    Lower,
    Upper,
    Digit,
    Symbol,
}

impl Class {
    /// The language's word for it, and how a sentence names it.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Class::Lower => ("lowercase", "lower-case letters"),
            Class::Upper => ("uppercase", "upper-case letters"),
            Class::Digit => ("digits", "digits"),
            Class::Symbol => ("symbols", "symbols"),
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Check {
    Length { min: u32 },
    Count { of: Class, min: u32 },
    Contains { any: Vec<String>, times: u32 },
    Avoids { any: Vec<String> },
    AvoidsName {},
    DigitSum { total: u32 },
    Month {},
    Roman {},
    RomanProduct { total: u32 },
    Element {},
    ElementSum { total: u32 },
    LeapYear {},
    MoonPhase {},
    OwnLength {},
    PrimeLength {},
    Pattern { regex: String },
}

impl Check {
    /// The rule in the language, under `says`.
    fn script(&self, says: &str) -> String {
        let body = match self {
            Check::Length { min } => return Example::Longer.with(says, *min),
            Check::AvoidsName {} => return Example::NoName.with(says, 0),
            Check::DigitSum { total } => return Example::DigitSum.with(says, *total),
            Check::Month {} => return Example::Month.with(says, 0),
            Check::Roman {} => return Example::Roman.with(says, 0),
            Check::RomanProduct { total } => return Example::RomanProduct.with(says, *total),
            Check::Element {} => return Example::Element.with(says, 0),
            Check::ElementSum { total } => return Example::ElementSum.with(says, *total),
            Check::LeapYear {} => return Example::LeapYear.with(says, 0),
            Check::MoonPhase {} => return Example::Moon.with(says, 0),
            Check::OwnLength {} => return Example::OwnLength.with(says, 0),
            Check::PrimeLength {} => return Example::Prime.with(says, 0),
            Check::Count { of, min } => format!("password.{}() >= {min}", of.words().0),
            Check::Contains { any, times: 1 } => format!("password.has({})", Quoted::list(any)),
            Check::Contains { any, times } => {
                format!("password.times({}) >= {times}", Quoted::list(any))
            }
            Check::Avoids { any } => format!("!password.has({})", Quoted::list(any)),
            Check::Pattern { regex } => format!("password.matches({})", Quoted::text(regex)),
        };
        format!("rule {} {{\n    {body}\n}}\n", Quoted::text(says))
    }

    /// The rule as a sentence, for one kept without the administrator's own.
    fn says(&self) -> String {
        match self {
            Check::Length { min } => format!("At least {min} characters"),
            Check::Count { of, min } => format!("At least {min} {}", of.words().1),
            Check::Contains { any, times: 1 } if any.len() == 1 => {
                format!("Contains {}", any.join(""))
            }
            Check::Contains { any, times: 1 } => format!("Contains one of: {}", any.join(", ")),
            Check::Contains { any, times } => format!("Contains {}, {times} times", any.join(", ")),
            Check::Avoids { any } => format!("Does not contain: {}", any.join(", ")),
            Check::AvoidsName {} => "Does not contain the person's sign-in name".into(),
            Check::DigitSum { total } => format!("The digits add up to {total}"),
            Check::Month {} => "Contains a month of the year".into(),
            Check::Roman {} => "Contains a Roman numeral, such as V or XII".into(),
            Check::RomanProduct { total } => format!("The Roman numerals multiply to {total}"),
            Check::Element {} => "Contains a two-letter chemical element, such as He".into(),
            Check::ElementSum { total } => {
                format!("The atomic numbers of its elements add up to {total}")
            }
            Check::LeapYear {} => "Contains a leap year".into(),
            Check::MoonPhase {} => "Contains today's moon as an emoji".into(),
            Check::OwnLength {} => "Contains its own length as a number".into(),
            Check::PrimeLength {} => "Its length is a prime number".into(),
            Check::Pattern { regex } => format!("Matches the pattern {regex}"),
        }
    }
}
