//! The settings an install carries, checked before they are kept.

use serde_json::Value;

use crate::{Invalid, Text};

/// A caller's settings: bounded, string keys and values only, no control
/// characters and no hostile depth or fan-out. Numbers stay numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Values;

impl Values {
    pub(crate) fn check(values: &Value) -> Result<Value, Invalid> {
        let bytes =
            serde_json::to_vec(values).map_err(|_| Invalid::new("values are not JSON".into()))?;
        if bytes.len() > 16 * 1024 {
            return Err(Invalid::new("values are larger than 16 KiB".into()));
        }
        Self::walk(values, 0)?;
        Ok(values.clone())
    }

    fn walk(value: &Value, depth: usize) -> Result<(), Invalid> {
        if depth > 6 {
            return Err(Invalid::new("values are nested too deeply".into()));
        }
        match value {
            Value::Object(map) => {
                if map.len() > 64 {
                    return Err(Invalid::new("too many settings".into()));
                }
                for (key, inner) in map {
                    if key.is_empty()
                        || key.chars().count() > 64
                        || !key.chars().all(Text::names_well)
                    {
                        return Err(Invalid::new("a setting name is not usable".into()));
                    }
                    Self::walk(inner, depth + 1)?;
                }
            }
            Value::Array(items) => {
                if items.len() > 64 {
                    return Err(Invalid::new("a setting has too many entries".into()));
                }
                for item in items {
                    Self::walk(item, depth + 1)?;
                }
            }
            Value::String(text)
                if text.chars().count() > 4096 || text.chars().any(char::is_control) =>
            {
                return Err(Invalid::new(
                    "a setting holds a string that is too long".into(),
                ));
            }
            _ => {}
        }
        Ok(())
    }
}
