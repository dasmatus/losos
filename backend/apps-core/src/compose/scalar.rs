//! Single values of a Compose file, where it may write one several ways.

use alloc::string::{String, ToString};
use serde_json::Value;

/// One value, read as what the setting it belongs to means.
pub(super) struct Scalar;

impl Scalar {
    /// Text, a number or a yes or no, as text.
    pub(super) fn text(value: &Value) -> Option<String> {
        match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            _ => None,
        }
    }

    /// A port, as a number or as text.
    pub(super) fn port(value: &Value) -> Option<u16> {
        match value {
            Value::Number(number) => number.as_u64().and_then(|port| u16::try_from(port).ok()),
            Value::String(text) => text.trim().parse().ok(),
            _ => None,
        }
    }
}
