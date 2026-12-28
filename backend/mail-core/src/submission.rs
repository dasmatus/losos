//! Sending a message the box built itself: import it, then submit it.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use serde_json::{json, Value};

use crate::fields::Fields;
use crate::{Address, Answers, Prepared, Refused};

/// The steps from an uploaded message to one that went.
pub struct Submission;

impl Submission {
    /// Import an uploaded message into Drafts, as sending a written one
    /// does.
    #[must_use]
    pub fn import_calls(account: &str, blob: &str, drafts: &str) -> Vec<Value> {
        vec![json!(["Email/import", {
            "accountId": account,
            "emails": { "m": {
                "blobId": blob,
                "mailboxIds": { drafts: true },
                "keywords": { "$draft": true, "$seen": true },
            } },
        }, "e"])]
    }

    /// The id of the imported message.
    /// # Errors
    /// When the server would not take it, and why.
    pub fn imported(resp: &Value) -> Result<String, Refused> {
        let args = Answers::new(resp).of("Email/import", "e")?;
        if let Some(why) = args.pointer("/notCreated/m").map(|e| {
            e.get("description")
                .or_else(|| e.get("type"))
                .and_then(Value::as_str)
                .unwrap_or("refused")
                .to_string()
        }) {
            tracing::warn!(why, "the mail server would not take a message");
            return Err(Refused::not_sent(&why));
        }
        args.pointer("/created/m/id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| Refused::odd("Email/import created"))
    }

    /// Submit an email already in Drafts, and move it to Sent once it went.
    #[must_use]
    pub fn calls(account: &str, identity: &str, email: &str, prep: &Prepared) -> Vec<Value> {
        vec![json!(["EmailSubmission/set", {
            "accountId": account,
            "create": { "send": { "identityId": identity, "emailId": email } },
            "onSuccessUpdateEmail": { "#send": prep.moved() },
        }, "s"])]
    }

    /// Whether the submitted message went.
    /// # Errors
    /// When the server would not send it, and why.
    pub fn sent(resp: &Value) -> Result<(), Refused> {
        if let Some(why) = Answers::set_failure(Answers::new(resp).of("EmailSubmission/set", "s")?)
        {
            tracing::warn!(why, "the mail server would not send a message");
            return Err(Refused::not_sent(&why));
        }
        Ok(())
    }

    /// Make the identity sending needs.
    #[must_use]
    pub fn identity_calls(account: &str, from: &Address) -> Vec<Value> {
        vec![json!(["Identity/set", {
            "accountId": account,
            "create": { "me": { "name": from.name().clone().unwrap_or_default(), "email": from.email() } },
        }, "i"])]
    }

    /// The id of the identity made.
    /// # Errors
    /// When the server would not make it, and why.
    pub fn identity(resp: &Value) -> Result<String, Refused> {
        let args = Answers::new(resp).of("Identity/set", "i")?;
        if let Some(why) = Answers::set_failure(args) {
            return Err(Refused::not_sent(&why));
        }
        args.pointer("/created/me")
            .and_then(|me| Fields::new(me).text("id"))
            .map(str::to_string)
            .ok_or_else(|| Refused::odd("Identity/set created"))
    }
}
