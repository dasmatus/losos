//! What sending needs to know first.

use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use serde_json::{json, Value};

use crate::fields::Fields;
use crate::{Answers, Folders, Refused};

/// The person's identity, the folders a message goes through, and the
/// threading headers of the message answered.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get(identity, drafts, sent, message_id), build)]
pub struct Prepared {
    identity: Option<String>,
    drafts: String,
    sent: String,
    /// `Message-ID`s of the answered message, and its references.
    message_id: Vec<String>,
    references: Vec<String>,
}

impl Prepared {
    #[must_use]
    pub fn calls(account: &str, in_reply_to: Option<&str>) -> Vec<Value> {
        let mut calls = vec![
            json!(["Identity/get", { "accountId": account }, "i"]),
            Folders::call(account),
        ];
        if let Some(id) = in_reply_to {
            calls.push(json!(["Email/get", {
                "accountId": account,
                "ids": [id],
                "properties": ["messageId", "references"],
            }, "r"]));
        }
        calls
    }

    /// What the calls found for the person at `address`.
    /// # Errors
    /// When the server refused, or a folder is missing.
    pub fn read(resp: &Value, address: &str) -> Result<Prepared, Refused> {
        let identity = Fields::new(Answers::new(resp).of("Identity/get", "i")?)
            .list("list")
            .and_then(|a| {
                a.iter().find(|i| {
                    Fields::new(i)
                        .text("email")
                        .is_some_and(|e| e.eq_ignore_ascii_case(address))
                })
            })
            .and_then(|i| Fields::new(i).text("id"))
            .map(str::to_string);
        let boxes = Folders::read(resp)?;
        let drafts = boxes
            .with_role("drafts")
            .ok_or_else(|| Refused::odd("no Drafts"))?;
        let sent = boxes
            .with_role("sent")
            .ok_or_else(|| Refused::odd("no Sent"))?;
        Ok(Prepared {
            identity,
            drafts: drafts.to_string(),
            sent: sent.to_string(),
            message_id: Self::answered(resp, "messageId"),
            references: Self::answered(resp, "references"),
        })
    }

    /// One list of ids on the message answered; empty when there is none.
    fn answered(resp: &Value, key: &str) -> Vec<String> {
        Fields::new(resp)
            .list("methodResponses")
            .and_then(|calls| {
                calls
                    .iter()
                    .find(|c| c.get(2).and_then(Value::as_str) == Some("r"))
            })
            .and_then(|c| c.pointer("/1/list/0"))
            .and_then(|m| Fields::new(m).list(key))
            .map_or_default(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
    }

    /// The `References` of an answer: the answered message's own, then it.
    pub(crate) fn thread(&self) -> Vec<String> {
        let mut references = self.references.clone();
        references.extend(self.message_id.iter().cloned());
        references
    }

    /// The patch that takes a sent message out of Drafts and into Sent.
    pub(crate) fn moved(&self) -> Value {
        json!({
            format!("mailboxIds/{}", self.drafts): null,
            format!("mailboxIds/{}", self.sent): true,
            "keywords/$draft": null,
        })
    }
}
