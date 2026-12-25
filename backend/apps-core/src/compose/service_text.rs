//! What a shaped service may carry into a stack file.
//!
//! Root's deploy script reads service names, images and platforms line by
//! line, so none may hold a space, a quote or a control character. Only a
//! command's words and the environment's values may hold a line break or tab.

use crate::apps::Refusal;
use alloc::{format, string::String, vec::Vec};
use serde_json::{Map, Value};

/// The services of one shaped project, checked before they are deployed.
pub struct ServiceText<'a> {
    services: &'a Map<String, Value>,
}

impl<'a> ServiceText<'a> {
    #[must_use]
    pub fn new(services: &'a Map<String, Value>) -> Self {
        Self { services }
    }

    /// Refuse a service whose text could reach past its own lines.
    ///
    /// # Errors
    /// The refusal, with the service named.
    pub fn check(&self) -> Result<(), Refusal> {
        for (name, service) in self.services {
            if !Self::is_name(name) {
                return Refusal::because(format!(
                    "The service name {name:?} cannot name a service here."
                ));
            }
            if Self::has_control(service, Self::is_loose) {
                return Refusal::because(format!(
                    "The service {name} has a line break or another control character in its settings."
                ));
            }
            let Value::Object(fields) = service else {
                continue;
            };
            self.check_fields(name, fields)?;
        }
        Ok(())
    }

    fn check_fields(&self, name: &str, fields: &Map<String, Value>) -> Result<(), Refusal> {
        if let Some(image) = fields.get("image") {
            if !image.as_str().is_some_and(Self::is_image) {
                return Refusal::because(format!(
                    "The service {name} names an image that is not one."
                ));
            }
        }
        if let Some(platform) = fields.get("platform") {
            if !platform.as_str().is_some_and(Self::is_platform) {
                return Refusal::because(format!(
                    "The service {name} asks for a platform that is not os/arch."
                ));
            }
        }
        let wanted: Vec<&str> = match fields.get("depends_on") {
            Some(Value::Object(others)) => others.keys().map(String::as_str).collect(),
            Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if let Some(other) = wanted
            .iter()
            .find(|other| !self.services.contains_key(**other))
        {
            return Refusal::because(format!(
                "The service {name} waits for {other}, which the app does not have."
            ));
        }
        Ok(())
    }

    /// A control character in any key or string, at any depth. `is_bad`
    /// judges the words of `command` and `entrypoint` and the values of
    /// `environment`; the rest may hold none at all.
    fn has_control(service: &Value, is_bad: fn(char) -> bool) -> bool {
        let Value::Object(fields) = service else {
            return Self::any_char(service, Self::is_strict);
        };
        fields.iter().any(|(key, value)| {
            Self::key_bad(key)
                || match (key.as_str(), value) {
                    ("command", Value::Array(words)) => {
                        words.iter().any(|word| Self::any_char(word, is_bad))
                    }
                    ("entrypoint", Value::Array(words)) => {
                        words.iter().enumerate().any(|(at, word)| {
                            Self::any_char(word, if at == 0 { Self::is_strict } else { is_bad })
                        })
                    }
                    ("environment", Value::Object(env)) => env
                        .iter()
                        .any(|(key, value)| Self::key_bad(key) || Self::any_char(value, is_bad)),
                    _ => Self::any_char(value, Self::is_strict),
                }
        })
    }

    fn any_char(value: &Value, is_bad: fn(char) -> bool) -> bool {
        match value {
            Value::String(text) => text.chars().any(is_bad),
            Value::Array(list) => list.iter().any(|one| Self::any_char(one, is_bad)),
            Value::Object(fields) => fields
                .iter()
                .any(|(key, value)| Self::key_bad(key) || Self::any_char(value, is_bad)),
            _ => false,
        }
    }

    fn key_bad(key: &str) -> bool {
        key.chars().any(Self::is_strict)
    }

    fn is_strict(letter: char) -> bool {
        letter.is_control()
    }

    /// What a quoted word may still carry: a line break or a tab.
    fn is_loose(letter: char) -> bool {
        letter.is_control() && !matches!(letter, '\n' | '\t')
    }

    /// A name Swarm takes after `<stack>_`: letters, digits, dashes and
    /// underscores, with a letter or digit at each end.
    fn is_name(name: &str) -> bool {
        let plain = |letter: char| letter.is_ascii_alphanumeric();
        name.starts_with(plain)
            && name.ends_with(plain)
            && name
                .chars()
                .all(|letter| plain(letter) || matches!(letter, '_' | '-'))
    }

    /// An image reference: registry, path, tag and digest characters only,
    /// so no space, quote or `$` reaches the deploy script.
    fn is_image(image: &str) -> bool {
        image.len() <= 512
            && image
                .chars()
                .next()
                .is_some_and(|first| first.is_ascii_alphanumeric())
            && image.chars().all(|letter| {
                letter.is_ascii_alphanumeric()
                    || matches!(letter, '.' | '_' | '/' | ':' | '@' | '-')
            })
    }

    /// `os/arch` or `os/arch/variant`, as `docker pull --platform` takes it.
    fn is_platform(platform: &str) -> bool {
        let parts: Vec<&str> = platform.split('/').collect();
        (2..=3).contains(&parts.len())
            && parts.iter().all(|part| {
                !part.is_empty()
                    && part.chars().all(|letter| {
                        letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_'
                    })
            })
    }
}

#[cfg(test)]
mod tests;
