//! The admin UI's message catalogue, read from the copy its build writes
//! (`basic/messages.<locale>.json`, admin-ui/app/build.ts), so a page
//! drawn here says what the script page says, in the same three languages.

mod locale;

use alloc::string::{String, ToString};
use serde_json::{Map, Value};

/// The three languages the box speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    En,
    Sk,
    De,
}

/// A value for a `{name}` placeholder.
#[derive(Debug, Clone)]
pub enum Var {
    Text(String),
    Number(i64),
}

impl From<&str> for Var {
    fn from(s: &str) -> Self {
        Var::Text(s.to_string())
    }
}

impl From<String> for Var {
    fn from(s: String) -> Self {
        Var::Text(s)
    }
}

impl From<i64> for Var {
    fn from(n: i64) -> Self {
        Var::Number(n)
    }
}

impl From<u64> for Var {
    fn from(n: u64) -> Self {
        Var::Number(i64::try_from(n).unwrap_or(i64::MAX))
    }
}

impl From<usize> for Var {
    fn from(n: usize) -> Self {
        Var::Number(i64::try_from(n).unwrap_or(i64::MAX))
    }
}

/// One language's catalogue.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(copy(locale))]
pub struct Messages {
    locale: Locale,
    map: Map<String, Value>,
}

impl Messages {
    /// From the JSON the admin UI's build wrote for `locale`. A file that
    /// does not parse is an empty catalogue: every key then shows as
    /// itself, which is ugly but never a blank page.
    #[must_use]
    pub fn parse(locale: Locale, json: &[u8]) -> Messages {
        let map = match serde_json::from_slice::<Value>(json) {
            Ok(Value::Object(map)) => map,
            _ => Map::new(),
        };
        Messages { locale, map }
    }

    /// A catalogue made in code, for tests.
    #[must_use]
    pub fn from_pairs(locale: Locale, pairs: &[(&str, &str)]) -> Messages {
        let map = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::String((*v).to_string())))
            .collect();
        Messages { locale, map }
    }

    #[must_use]
    pub fn has(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }

    /// The text for `key`.
    #[must_use]
    pub fn t(&self, key: &str) -> String {
        self.tv(key, &[])
    }

    /// The text for `key` with its `{name}` placeholders filled and, for a
    /// plural entry, the form `count` asks for.
    #[must_use]
    pub fn tv(&self, key: &str, vars: &[(&str, Var)]) -> String {
        let count = vars.iter().find_map(|(k, v)| match v {
            Var::Number(n) if *k == "count" => Some(*n),
            _ => None,
        });
        let template = match self.map.get(key) {
            Some(Value::String(s)) => s.as_str(),
            Some(Value::Object(forms)) => {
                let form = count.map_or("other", |n| self.locale.plural(n));
                forms
                    .get(form)
                    .or_else(|| forms.get("other"))
                    .and_then(Value::as_str)
                    .unwrap_or(key)
            }
            _ => key,
        };
        self.fill(template, vars)
    }

    fn fill(&self, template: &str, vars: &[(&str, Var)]) -> String {
        if vars.is_empty() {
            return template.to_string();
        }
        let mut out = String::with_capacity(template.len());
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            match after.find('}') {
                Some(close)
                    if after[..close]
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_') =>
                {
                    let name = &after[..close];
                    match vars.iter().find(|(k, _)| *k == name) {
                        Some((_, Var::Text(s))) => out.push_str(s),
                        Some((_, Var::Number(n))) => out.push_str(&self.locale.number(*n)),
                        None => {
                            out.push('{');
                            out.push_str(name);
                            out.push('}');
                        }
                    }
                    rest = &after[close + 1..];
                }
                _ => {
                    out.push('{');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests;
