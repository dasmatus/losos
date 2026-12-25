//! Deleting a message: to the bin first, for good from there.

use alloc::{string::String, vec, vec::Vec};

use serde_json::{json, Value};

use crate::fields::Fields;
use crate::{Answers, Refused};

/// The calls that delete a message.
pub struct Deletion;

impl Deletion {
    /// Read only the mailbox membership needed to decide how to delete a
    /// message.
    #[must_use]
    pub fn check_calls(account: &str, id: &str) -> Vec<Value> {
        vec![json!(["Email/get", {
            "accountId": account,
            "ids": [id],
            "properties": ["mailboxIds"],
        }, "g"])]
    }

    /// The folders the message is in.
    /// # Errors
    /// When the message is not there.
    pub fn mailbox_ids(resp: &Value) -> Result<Vec<String>, Refused> {
        Fields::new(Answers::new(resp).email()?)
            .names("mailboxIds")
            .ok_or_else(|| Refused::odd("Email/get mailboxIds"))
    }

    #[must_use]
    pub fn destroy_calls(account: &str, id: &str) -> Vec<Value> {
        vec![json!(["Email/set", { "accountId": account, "destroy": [id] }, "s"])]
    }
}
