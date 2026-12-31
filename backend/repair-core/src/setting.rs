//! The words of a command and the mounts of a service, read from any of the
//! forms Compose takes.

use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

/// A `command` or a healthcheck's `test`.
pub(crate) struct Words;

impl Words {
    /// The words, `None` for a shell line whose quoting only its shell can
    /// read: such a command is neither shown nor changed.
    pub(crate) fn of(value: &Value) -> Option<Vec<String>> {
        match value {
            Value::Array(list) => list
                .iter()
                .map(|word| match word {
                    Value::String(text) => Some(text.clone()),
                    Value::Number(number) => Some(number.to_string()),
                    _ => None,
                })
                .collect(),
            Value::String(line) if !line.contains(['"', '\'', '\\', '$', '`', '\n']) => {
                Some(line.split_whitespace().map(ToOwned::to_owned).collect())
            }
            _ => None,
        }
    }
}

/// One mount of a named volume.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Mounted {
    /// Where it is in the service's `volumes`.
    place: usize,
    volume: String,
    path: String,
    /// `:ro` and the like, with the colon.
    options: String,
    /// Written as a map rather than as `volume:/path`.
    is_map: bool,
}

impl Mounted {
    /// The named volumes of `service`. Files and folders the app brought are
    /// not among them.
    pub(crate) fn all(service: &Value) -> Vec<Self> {
        let list = service.get("volumes").and_then(Value::as_array);
        list.into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(place, entry)| Self::one(place, entry))
            .filter(|mount| !mount.volume.starts_with(['.', '/', '~']))
            .collect()
    }

    fn one(place: usize, entry: &Value) -> Option<Self> {
        if let Value::String(text) = entry {
            let mut parts = text.splitn(3, ':');
            let (volume, path) = (parts.next()?, parts.next()?);
            let options = parts
                .next()
                .map_or_else(String::new, |rest| [":", rest].concat());
            return Some(Self {
                place,
                volume: volume.to_owned(),
                path: path.to_owned(),
                options,
                is_map: false,
            });
        }
        let text = |key: &str| entry.get(key).and_then(Value::as_str);
        (text("type").unwrap_or("volume") == "volume").then_some(())?;
        Some(Self {
            place,
            volume: text("source")?.to_owned(),
            path: text("target")?.to_owned(),
            options: String::new(),
            is_map: true,
        })
    }
}
