//! The settings a service's own `environment` gives it.

use super::super::scalar::Scalar;
use crate::apps::Refusal;
use alloc::{format, string::ToString};
use serde_json::{json, Map, Value};

/// A service's `environment`.
pub(super) struct Environment;

impl Environment {
    /// Every setting as text. Compose takes a map or a list of `KEY=value`.
    pub(super) fn read(service: &str, value: Value) -> Result<Value, Refusal> {
        let mut settings = Map::new();
        let strangely = || {
            Refusal::because(format!(
                "The service {service} lists its environment strangely."
            ))
        };
        match value {
            Value::Object(own) => {
                for (key, value) in own {
                    if value.is_null() {
                        continue;
                    }
                    let Some(value) = Scalar::text(&value) else {
                        return Refusal::because(format!(
                            "The service {service} sets {key} to something that is not text."
                        ));
                    };
                    settings.insert(key, json!(value));
                }
            }
            Value::Array(list) => {
                for entry in list {
                    let Some(line) = entry.as_str() else {
                        return strangely();
                    };
                    // `KEY` alone takes the value from the shell that starts
                    // the app, and that shell has nothing for it.
                    if let Some((key, value)) = line.split_once('=') {
                        settings.insert(key.to_string(), json!(value));
                    }
                }
            }
            _ => return strangely(),
        }
        Ok(Value::Object(settings))
    }
}
