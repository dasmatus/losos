//! Sending a message as it was written: Stalwart makes the bytes.

use alloc::{string::ToString, vec, vec::Vec};

use serde_json::{json, Value};

use crate::{Address, Answers, Draft, Prepared, Refused, Submission};

/// A draft without an `OpenPGP` body, and who it is from.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Written<'a> {
    from: &'a Address,
    draft: &'a Draft,
    /// The `Autocrypt:` header's value, when the person has a key.
    autocrypt: Option<&'a str>,
}

impl Written<'_> {
    /// Write the message into Drafts and submit it; on success the server
    /// moves it to Sent. A missing identity is made in the same request.
    #[must_use]
    pub fn calls(&self, account: &str, prep: &Prepared) -> Vec<Value> {
        let mut calls = Vec::new();
        let identity = if let Some(id) = prep.identity() {
            id.clone()
        } else {
            calls.extend(Submission::identity_calls(account, self.from));
            "#me".to_string()
        };
        calls.push(json!(["Email/set", {
            "accountId": account,
            "create": { "draft": self.email(prep) },
        }, "e"]));
        calls.extend(Submission::calls(account, &identity, "#draft", prep));
        calls
    }

    fn email(&self, prep: &Prepared) -> Value {
        let draft = self.draft;
        let to: Vec<Value> = draft.to().iter().map(|e| json!({ "email": e })).collect();
        let cc: Vec<Value> = draft.cc().iter().map(|e| json!({ "email": e })).collect();
        let mut email = json!({
            "mailboxIds": { prep.drafts().clone(): true },
            "keywords": { "$draft": true, "$seen": true },
            "from": [{ "name": self.from.name(), "email": self.from.email() }],
            "to": to,
            "subject": draft.subject(),
            "bodyValues": { "t": { "value": draft.text() } },
            "textBody": [{ "partId": "t", "type": "text/plain" }],
        });
        if !draft.attached().is_empty() {
            email["attachments"] = draft
                .attached()
                .iter()
                .map(|a| json!({ "blobId": a.blob_id(), "type": a.kind(), "name": a.name(), "disposition": "attachment" }))
                .collect();
        }
        if !cc.is_empty() {
            email["cc"] = Value::Array(cc);
        }
        if !prep.message_id().is_empty() {
            email["inReplyTo"] = json!(prep.message_id());
            email["references"] = json!(prep.thread());
        }
        if let Some(value) = self.autocrypt {
            email["header:Autocrypt:asRaw"] = json!(value);
        }
        email
    }

    /// Whether the message went: every step's `/set` succeeded.
    /// # Errors
    /// When the server would not send it, and why.
    pub fn sent(resp: &Value, made_identity: bool) -> Result<(), Refused> {
        let mut steps = vec![("Email/set", "e"), ("EmailSubmission/set", "s")];
        if made_identity {
            steps.insert(0, ("Identity/set", "i"));
        }
        for (name, tag) in steps {
            if let Some(why) = Answers::set_failure(Answers::new(resp).of(name, tag)?) {
                tracing::warn!(step = name, why, "the mail server would not send a message");
                return Err(Refused::not_sent(&why));
            }
        }
        Ok(())
    }
}
