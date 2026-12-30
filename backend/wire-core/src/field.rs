//! One field out of a request's JSON body.

use alloc::string::{String, ToString};

use serde_json::Value;

/// Reads fields; a missing one and one of the wrong kind are both `None`.
#[derive(Debug, Clone, Copy)]
pub struct Field;

impl Field {
    /// The `name` in a request body, trimmed, and the whole document.
    #[must_use]
    pub fn named(body: &[u8]) -> Option<(String, Value)> {
        let doc = serde_json::from_slice::<Value>(body).ok()?;
        let name = doc.get("name")?.as_str()?.trim().to_string();
        Some((name, doc))
    }

    /// A whole number that is not negative.
    #[must_use]
    pub fn number(doc: &Value, key: &str) -> Option<u64> {
        doc.get(key).and_then(Value::as_u64)
    }

    /// Text, as it was sent.
    #[must_use]
    pub fn text(doc: &Value, key: &str) -> Option<String> {
        doc.get(key).and_then(Value::as_str).map(str::to_string)
    }

    /// A whole number of USDC base units, as a JSON number or decimal text.
    #[must_use]
    pub fn units(doc: &Value, key: &str) -> Option<u64> {
        let value = doc.get(key)?;
        value
            .as_u64()
            .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
    }

    /// The order ID in the edge's answer about a Binance order, when it is one.
    #[must_use]
    pub fn order_id(order: &Value) -> Option<&str> {
        order.get("order_id").and_then(Value::as_str).filter(|id| {
            id.len() == 32
                && id
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        })
    }

    /// RFC 5987 percent-encoding for a `filename*` parameter.
    #[must_use]
    pub fn percent(text: &str) -> String {
        text.bytes()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                    char::from(byte).to_string()
                } else {
                    alloc::format!("%{byte:02X}")
                }
            })
            .collect()
    }
}
