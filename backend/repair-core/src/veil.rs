//! The values and names hidden from OpenCode, and how its answer gets them
//! back. The same value has the same placeholder everywhere, so a password
//! that differs between two services still shows as a difference.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::swaps::Swaps;
use super::Refused;

/// Everything hidden from one service's material.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Veil {
    /// The value behind `<value-N>`, and what may be said about it.
    values: Vec<(String, &'static str)>,
    /// The name behind an alias such as `service-1`.
    names: Vec<(String, String)>,
}

/// The longest and shortest secret the box makes, and its usual length.
#[derive(Debug, Clone, Copy)]
enum SecretChars {
    Least = 16,
    Usual = 32,
    Most = 128,
}

impl Veil {
    /// The placeholder of `value`.
    pub(crate) fn hide(&mut self, value: &str, about: &'static str) -> String {
        let known = self.values.iter().position(|(hidden, _)| hidden == value);
        let at = known.unwrap_or_else(|| {
            self.values.push((value.to_owned(), about));
            self.values.len() - 1
        });
        format!("<value-{}>", at + 1)
    }

    /// The alias of the service or volume called `name`.
    pub(crate) fn alias(&mut self, sort: &str, name: &str) -> String {
        let start = format!("{sort}-");
        if let Some(alias) = self.alias_of(&start, name) {
            return alias.to_owned();
        }
        let taken = self
            .names
            .iter()
            .filter(|(_, alias)| alias.starts_with(&start))
            .count();
        let alias = format!("{start}{}", taken + 1);
        self.names.push((name.to_owned(), alias.clone()));
        alias
    }

    fn alias_of(&self, start: &str, name: &str) -> Option<&str> {
        self.names
            .iter()
            .find(|(real, alias)| real == name && alias.starts_with(start))
            .map(|(_, alias)| alias.as_str())
    }

    /// The alias of a service, when `name` is one.
    pub(crate) fn service(&self, name: &str) -> Option<&str> {
        self.alias_of("service-", name)
    }

    /// The name behind `alias`.
    #[must_use]
    pub fn name(&self, alias: &str) -> Option<&str> {
        self.names
            .iter()
            .find(|(_, one)| one == alias)
            .map(|(real, _)| real.as_str())
    }

    /// The hidden values, for a log cleaner that wants them first.
    pub fn values(&self) -> impl Iterator<Item = &str> {
        self.values.iter().map(|(value, _)| value.as_str())
    }

    /// `line` with every hidden value and name in its place.
    #[must_use]
    pub fn over(&self, line: &str) -> String {
        let values = self.values.iter().enumerate();
        let mut swaps = Swaps::default();
        for (at, (value, _)) in values {
            swaps.add(value, format!("<value-{}>", at + 1), value.len() < 4);
        }
        for (name, alias) in &self.names {
            swaps.add(name, alias.clone(), true);
        }
        swaps.over(line)
    }

    /// What each placeholder stands for, as far as OpenCode may know.
    pub(crate) fn hints(&self) -> Value {
        let hints: Map<String, Value> = self
            .values
            .iter()
            .enumerate()
            .map(|(at, (_, about))| (format!("<value-{}>", at + 1), Value::from(*about)))
            .collect();
        Value::Object(hints)
    }

    /// `text` with what its placeholders and aliases stand for. `secret`
    /// gives the text of the new secret with that number and length.
    pub(crate) fn lift(
        &self,
        text: &str,
        secret: &mut dyn FnMut(usize, usize) -> String,
    ) -> Result<String, Refused> {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find('<') {
            let (before, after) = rest.split_at(at);
            out.push_str(&self.named(before));
            let end = after.find('>').ok_or(Refused::Placeholder)?;
            let token = &after[1..end];
            out.push_str(&match token.strip_prefix("value-") {
                Some(number) => self.value(number).ok_or(Refused::Placeholder)?,
                None => Self::new_secret(token, secret).ok_or(Refused::Placeholder)?,
            });
            rest = &after[end + 1..];
        }
        out.push_str(&self.named(rest));
        Ok(out)
    }

    fn value(&self, number: &str) -> Option<String> {
        let at: usize = number.parse().ok()?;
        self.values
            .get(at.checked_sub(1)?)
            .map(|(value, _)| value.clone())
    }

    /// `new-secret-2`, or `new-secret-2:64` for a length.
    fn new_secret(token: &str, secret: &mut dyn FnMut(usize, usize) -> String) -> Option<String> {
        let asked = token.strip_prefix("new-secret-")?;
        let (number, chars) = match asked.split_once(':') {
            Some((number, chars)) => (number, chars.parse().ok()?),
            None => (asked, SecretChars::Usual as usize),
        };
        let fits = (SecretChars::Least as usize..=SecretChars::Most as usize).contains(&chars);
        fits.then_some(())?;
        Some(secret(number.parse().ok()?, chars))
    }

    /// `text` with the services' own names, and dots for hidden values.
    pub(crate) fn told(&self, text: &str) -> String {
        let mut swaps = Swaps::default();
        for at in 1..=self.values.len() {
            swaps.add(&format!("<value-{at}>"), "\u{2026}".to_owned(), false);
        }
        swaps.over(&self.named(text))
    }

    fn named(&self, text: &str) -> String {
        let mut swaps = Swaps::default();
        for (name, alias) in &self.names {
            swaps.add(alias, name.clone(), true);
        }
        swaps.over(text)
    }
}
