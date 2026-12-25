//! Calls to the server's registry, and reading what it answered.

use alloc::{format, string::String, vec::Vec};

use serde_json::{json, Value};

/// JMAP with the registry's capabilities.
pub struct Calls;

impl Calls {
    /// A JMAP request of `calls`.
    #[must_use]
    pub fn envelope(calls: Vec<Value>) -> Value {
        json!({
            "using": ["urn:ietf:params:jmap:core", "urn:stalwart:jmap"],
            "methodCalls": Value::Array(calls),
        })
    }

    /// The arguments of the one answer in `resp`, which must be named
    /// `name`.
    /// # Errors
    /// The error the server gave instead.
    pub fn answer<'a>(resp: &'a Value, name: &str) -> Result<&'a Value, String> {
        let calls = resp
            .get("methodResponses")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("no answer to {name}: {resp}"))?;
        let call = calls
            .first()
            .and_then(Value::as_array)
            .ok_or_else(|| format!("no answer to {name}"))?;
        if call.first().and_then(Value::as_str) == Some(name) {
            Ok(call.get(1).unwrap_or(&Value::Null))
        } else {
            Err(format!("{name}: {}", call.get(1).unwrap_or(&Value::Null)))
        }
    }

    /// What a `set` answer refused, in words; `None` when it took
    /// everything.
    #[must_use]
    pub fn refused(args: &Value) -> Option<String> {
        let mut out = Vec::new();
        for field in ["notCreated", "notUpdated", "notDestroyed"] {
            if let Some(map) = args.get(field).and_then(Value::as_object) {
                for (id, why) in map {
                    out.push(format!("{field} {id}: {why}"));
                }
            }
        }
        (!out.is_empty()).then(|| out.join("; "))
    }
}
