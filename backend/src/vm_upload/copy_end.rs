//! How a copy to the edge ended, in the words the page shows.

use crate::market::Refused;
use serde_json::Value;

/// How a copy ended.
pub(crate) enum End {
    /// The edge keeps the image under this id.
    Stored(String),
    /// Why it does not, in words for the page.
    Failed(String),
}

impl End {
    pub(super) fn of(stored: Result<Value, Refused>) -> Self {
        match stored {
            Ok(kept) => match kept.get("upload_id").and_then(Value::as_str) {
                Some(id) => End::Stored(id.to_string()),
                None => End::Failed("the edge did not take the image".to_string()),
            },
            Err(refused) => End::Failed(refused.message().clone()),
        }
    }
}
