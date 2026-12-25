//! The type of an answer, before its shape is read.

use alloc::string::{String, ToString};

use serde_json::Value;

use crate::Error;

/// One answer from `SimpleX`, before its type is checked.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Answer(Value);

impl Answer {
    /// The answer when its type is one of `wanted`; a typed error else.
    pub(crate) fn expect(self, wanted: &[&str]) -> Result<Value, Error> {
        let actual = self.kind().to_string();
        if actual == "chatCmdError" {
            let error_type = self.refusal();
            tracing::warn!(error_type = %error_type, "super duper secure messaging: SimpleX refused");
            return Err(Error::ChatCmdError(error_type));
        }
        if wanted.contains(&actual.as_str()) {
            return Ok(self.0);
        }
        tracing::warn!(error_type = %actual, "super duper secure messaging: unexpected answer");
        Err(Error::SimpleX(actual))
    }

    /// The answer's `type`, or `unknown`.
    pub(crate) fn kind(&self) -> &str {
        self.0
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
    }

    /// A `chatCmdError`'s error type, never its message.
    pub(crate) fn refusal(&self) -> String {
        let chat_error = self.0.get("chatError");
        chat_error
            .and_then(|error| error.get("errorType"))
            .and_then(|kind| kind.get("type"))
            .and_then(Value::as_str)
            .or_else(|| {
                chat_error
                    .and_then(|error| error.get("type"))
                    .and_then(Value::as_str)
            })
            .unwrap_or("unknown")
            .to_string()
    }
}
