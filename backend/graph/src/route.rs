//! A field's route, and the call a set of arguments makes on it.

use async_graphql::Name;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::Value;

/// The route behind a field: `GET /api/jobs/{id}/logs`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit(reads))]
pub struct Route {
    method: String,
    pattern: String,
    /// Whether calling it changes nothing.
    reads: bool,
}

/// The body a call carries.
#[derive(Debug, Clone, PartialEq)]
pub enum Payload {
    None,
    Json(Value),
    Text(String),
}

/// One call of a route, ready to be carried to it.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, set(target), take(payload), build)]
pub struct Call {
    method: String,
    /// The route's pattern, as the route table spells it.
    pattern: String,
    /// The path with its arguments filled in, and the query string.
    target: String,
    payload: Payload,
}

impl Route {
    /// The route `METHOD /path` spells, if it is one. A GET reads, and so
    /// does any other whose field says `reads: true`.
    #[must_use]
    pub fn parse(spelled: &str) -> Option<Route> {
        let (method, pattern) = spelled.split_once(' ')?;
        let known = matches!(method, "GET" | "POST" | "PUT" | "PATCH" | "DELETE");
        let whole = |segment: &str| !segment.contains(['{', '}']) || Self::param(segment).is_some();
        let spelled = pattern.starts_with('/') && pattern.split('/').all(whole);
        (known && spelled).then(|| Route {
            method: method.to_string(),
            pattern: pattern.to_string(),
            reads: method == "GET",
        })
    }

    /// The arguments the path is made of, in order.
    pub(crate) fn params(&self) -> impl Iterator<Item = &str> {
        self.pattern
            .split('/')
            .filter_map(|segment| Some(Self::param(segment)?.0))
    }

    /// The argument a segment of the pattern stands for, and whether it
    /// takes the rest of the path, slashes included: `{path:.*}`.
    fn param(segment: &str) -> Option<(&str, bool)> {
        let inside = segment.strip_prefix('{')?.strip_suffix('}')?;
        Some(match inside.strip_suffix(":.*") {
            Some(name) => (name, true),
            None => (inside, false),
        })
    }

    /// Whether this argument is the body, not a part of the URL.
    pub(crate) fn carries(&self, name: &str) -> bool {
        let filled = self.params().any(|param| param == name);
        self.method != "GET" && !filled && matches!(name, "input" | "text")
    }

    /// The call these arguments make: one named in the path fills it, and
    /// every other goes into the query string. Off a GET, `input` is the
    /// JSON body instead and `text` the body as it stands.
    pub(crate) fn call(&self, arguments: &[(Name, Value)]) -> Option<Call> {
        let mut target = self.path(arguments)?;
        let mut query = Vec::new();
        let mut payload = Payload::None;
        for (name, value) in arguments {
            if value.is_null() || self.params().any(|param| param == name.as_str()) {
                continue;
            }
            match name.as_str() {
                "input" if self.method != "GET" => payload = Payload::Json(value.clone()),
                "text" if self.method != "GET" => payload = Payload::Text(Self::word(value)?),
                _ => query.push(format!("{name}={}", Self::encoded(&Self::word(value)?))),
            }
        }
        if !query.is_empty() {
            target = format!("{target}?{}", query.join("&"));
        }
        Some(Call {
            method: self.method.clone(),
            pattern: self.pattern.clone(),
            target,
            payload,
        })
    }

    /// The pattern with its arguments filled in.
    fn path(&self, arguments: &[(Name, Value)]) -> Option<String> {
        let filled: Option<Vec<String>> = self
            .pattern
            .split('/')
            .map(|segment| {
                let Some((param, tail)) = Self::param(segment) else {
                    return Some(segment.to_string());
                };
                let (_, value) = arguments.iter().find(|(name, _)| name.as_str() == param)?;
                let word = Self::word(value)?;
                if !tail {
                    return Self::segment(&word);
                }
                let parts: Option<Vec<_>> = word.split('/').map(Self::segment).collect();
                Some(parts?.join("/"))
            })
            .collect();
        Some(filled?.join("/"))
    }

    /// One path segment. An empty one, `.` and `..` would name another
    /// route, so they name none.
    fn segment(word: &str) -> Option<String> {
        (!matches!(word, "" | "." | "..")).then(|| Self::encoded(word))
    }

    /// A string, number or boolean as the text a URL carries.
    fn word(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(truth) => Some(truth.to_string()),
            _ => None,
        }
    }

    /// Everything but letters, digits, `-`, `_`, `.` and `~`, percent-encoded.
    fn encoded(word: &str) -> String {
        let reserved = &const {
            NON_ALPHANUMERIC
                .remove(b'-')
                .remove(b'_')
                .remove(b'.')
                .remove(b'~')
        };
        utf8_percent_encode(word, reserved).to_string()
    }
}
