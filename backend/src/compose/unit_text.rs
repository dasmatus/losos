//! What a shaped service may carry into a generated unit file.
//!
//! With `losos.apps.quadlets` root writes every service of an app as a
//! `.container` file (`modules/apps.nix`), one `Key=value` per line. A line
//! break in any value would start a section of the app's own choosing, run
//! as root, so the text is checked here and again in the generator. Only a
//! command's words and the environment's values may hold a line break or a
//! tab: the generator writes those as escaped, quoted words.

use crate::apps::{refuse, Refusal};
use serde_json::{Map, Value};

/// The services of one shaped project, checked before they are written.
pub struct UnitText<'a> {
    services: &'a Map<String, Value>,
}

impl<'a> UnitText<'a> {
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
                return refuse(format!("The service name {name:?} cannot name a unit."));
            }
            if Self::has_control(service, Self::is_loose) {
                return refuse(format!(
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
                return refuse(format!(
                    "The service {name} names an image that is not one."
                ));
            }
        }
        if let Some(platform) = fields.get("platform") {
            if !platform.as_str().is_some_and(Self::is_platform) {
                return refuse(format!(
                    "The service {name} asks for a platform that is not os/arch."
                ));
            }
        }
        let wanted: Vec<&str> = match fields.get("depends_on") {
            Some(Value::Object(m)) => m.keys().map(String::as_str).collect(),
            Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if let Some(other) = wanted.iter().find(|d| !self.services.contains_key(**d)) {
            return refuse(format!(
                "The service {name} waits for {other}, which the app does not have."
            ));
        }
        Ok(())
    }

    /// A control character in any key or string, at any depth. Of a
    /// service's fields, `is_bad` judges each string in `command`, in
    /// `entrypoint` past its first word and among `environment`'s values.
    fn has_control(service: &Value, is_bad: fn(char) -> bool) -> bool {
        let Value::Object(fields) = service else {
            return Self::any_char(service, Self::is_strict);
        };
        fields.iter().any(|(key, value)| {
            Self::key_bad(key)
                || match (key.as_str(), value) {
                    ("command", Value::Array(words)) => {
                        words.iter().any(|w| Self::any_char(w, is_bad))
                    }
                    ("entrypoint", Value::Array(words)) => {
                        words.iter().enumerate().any(|(i, w)| {
                            Self::any_char(w, if i == 0 { Self::is_strict } else { is_bad })
                        })
                    }
                    ("environment", Value::Object(env)) => env
                        .iter()
                        .any(|(k, v)| Self::key_bad(k) || Self::any_char(v, is_bad)),
                    _ => Self::any_char(value, Self::is_strict),
                }
        })
    }

    fn any_char(value: &Value, is_bad: fn(char) -> bool) -> bool {
        match value {
            Value::String(s) => s.chars().any(is_bad),
            Value::Array(list) => list.iter().any(|v| Self::any_char(v, is_bad)),
            Value::Object(m) => m
                .iter()
                .any(|(k, v)| Self::key_bad(k) || Self::any_char(v, is_bad)),
            _ => false,
        }
    }

    fn key_bad(key: &str) -> bool {
        key.chars().any(Self::is_strict)
    }

    fn is_strict(c: char) -> bool {
        c.is_control()
    }

    /// What a quoted word may still carry: a line break or a tab.
    fn is_loose(c: char) -> bool {
        c.is_control() && !matches!(c, '\n' | '\t')
    }

    /// The same names Compose and a unit file both take.
    fn is_name(name: &str) -> bool {
        name.len() <= 63
            && name
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    }

    /// An image reference: registry, path, tag and digest characters only,
    /// so no space, quote, `%` or `$` reaches the unit's command line.
    fn is_image(image: &str) -> bool {
        image.len() <= 512
            && image
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric())
            && image.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | ':' | '@' | '-')
            })
    }

    /// `os/arch` or `os/arch/variant`, as `--platform` takes it. It goes on
    /// `PodmanArgs=`, which is split on spaces into flags of Podman's own.
    fn is_platform(platform: &str) -> bool {
        let parts: Vec<&str> = platform.split('/').collect();
        (2..=3).contains(&parts.len())
            && parts.iter().all(|p| {
                !p.is_empty()
                    && p.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            })
    }
}

#[cfg(test)]
mod tests;
