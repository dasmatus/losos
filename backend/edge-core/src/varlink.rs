//! Varlink's framing: JSON over a stream socket, each message ended by a NUL.
//! The field names are systemd 261's `io.systemd.Resolve` interface
//! (src/shared/varlink-io.systemd.Resolve.c). lososd owns the socket.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{json, Value};

/// The calls the box makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Varlink;

impl Varlink {
    /// One call: its JSON and the NUL that ends a message. `more` asks for a
    /// stream of replies, which `BrowseServices` requires (resolved answers
    /// anything else with `org.varlink.service.ExpectedMore`).
    #[must_use]
    pub fn call(method: &str, parameters: &Value, more: bool) -> Vec<u8> {
        let mut call = json!({ "method": method, "parameters": parameters });
        if more {
            call["more"] = Value::Bool(true);
        }
        let mut bytes = call.to_string().into_bytes();
        bytes.push(0);
        bytes
    }
}

/// One Varlink reply that was not an error.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, take(parameters))]
pub struct VarlinkReply {
    /// `Null` when the reply carried none: sd-varlink leaves an empty
    /// parameters object out of the message altogether.
    parameters: Value,
    /// More replies follow on this call.
    continues: bool,
}

impl VarlinkReply {
    /// Parse one message, its NUL already removed.
    ///
    /// # Errors
    /// The message is not a JSON object, or it is a Varlink error: its name
    /// and any parameters, which is what the journal says about it.
    pub fn parse(message: &[u8]) -> Result<Self, String> {
        let value: Value = serde_json::from_slice(message)
            .map_err(|error| format!("not a Varlink message: {error}"))?;
        if !value.is_object() {
            return Err("not a Varlink message: not a JSON object".into());
        }
        let parameters = value.get("parameters").cloned().unwrap_or(Value::Null);
        if let Some(error) = value.get("error") {
            let name = error.as_str().unwrap_or("an unnamed Varlink error");
            return Err(match parameters {
                Value::Null => name.to_string(),
                detail => format!("{name} {detail}"),
            });
        }
        Ok(VarlinkReply {
            parameters,
            continues: value.get("continues").and_then(Value::as_bool) == Some(true),
        })
    }
}
