//! The rules an administrator adds for passwords on this box, over the four
//! every password keeps ([`Secret::chosen`]). A rule is data: a [`Check`] and maybe
//! a sentence of their own. The admin pages evaluate the same rules
//! (`admin-ui/app/src/lib/password-rules/`), this side decides;
//! `backend/password-rules.json` holds the cases both sides are tested on.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_people_core::password::Secret;
use serde::{Deserialize, Serialize};

mod check;
mod elements;
mod limits;
mod roman;
mod tally;
#[cfg(test)]
mod tests;
mod words;

pub use check::{Check, Class};
use limits::Limit;

/// Who the password is for and when it is set: two checks look at these.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(now), new)]
pub struct Setting<'a> {
    /// The person's sign-in name.
    name: &'a str,
    /// Seconds since the epoch.
    now: u64,
}

/// One rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// The administrator's own words for it, shown in place of ours.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    label: String,
    check: Check,
}

impl Rule {
    /// The rule as one sentence. It never quotes the password.
    fn sentence(&self) -> String {
        if self.label.is_empty() {
            self.check.sentence()
        } else {
            format!("password does not keep this box's rule: {}", self.label)
        }
    }

    fn validate(&self) -> Result<(), String> {
        if self.label.chars().count() > Limit::LabelChars.size() {
            return Err(format!(
                "a rule's own words are at most {} characters",
                Limit::LabelChars.size()
            ));
        }
        if self.label.chars().any(char::is_control) {
            return Err("a rule's own words are one line of text".to_string());
        }
        self.check.validate()
    }
}

/// The rules of one box, in the order they are shown.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(deny_unknown_fields)]
pub struct PasswordRules {
    #[serde(default)]
    rules: Vec<Rule>,
}

impl PasswordRules {
    /// Whether these rules can be saved: each is well formed and `example`
    /// keeps them all, and the four every password keeps.
    /// # Errors
    /// With a sentence that says what is wrong.
    pub fn validate(&self, example: &str, setting: Setting<'_>) -> Result<(), String> {
        if self.rules.len() > Limit::Rules.size() {
            return Err(format!("a box has at most {} rules", Limit::Rules.size()));
        }
        self.rules.iter().try_for_each(Rule::validate)?;
        if self.rules.is_empty() {
            return Ok(());
        }
        Secret::chosen(example)
            .and_then(|_| self.keep(example, setting))
            .map_err(|why| format!("the example password does not fit: {why}"))
    }

    /// Whether each of `people` could choose `example` too, so rules that name
    /// somebody never leave them without a password. Only the rules that
    /// depend on the person: [`PasswordRules::validate`] has tried the rest.
    /// # Errors
    /// With the person and the rule their password could not keep.
    pub fn suit<'a>(
        &self,
        example: &str,
        now: u64,
        people: impl IntoIterator<Item = &'a str>,
    ) -> Result<(), String> {
        let personal = PasswordRules {
            rules: self
                .rules
                .iter()
                .filter(|rule| rule.check.is_personal())
                .cloned()
                .collect(),
        };
        people.into_iter().try_for_each(|name| {
            personal
                .keep(example, Setting { name, now })
                .map_err(|why| format!("the example password would not do for {name}: {why}"))
        })
    }

    /// Whether `password` keeps every rule.
    /// # Errors
    /// With the sentence of the first rule it breaks.
    pub fn keep(&self, password: &str, setting: Setting<'_>) -> Result<(), String> {
        self.rules
            .iter()
            .find(|rule| !rule.check.met(password, setting))
            .map_or(Ok(()), |broken| Err(broken.sentence()))
    }
}
