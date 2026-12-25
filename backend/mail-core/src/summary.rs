//! One line of a mailbox's list.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde::Serialize;
use serde_json::Value;

use crate::fields::Fields;
use crate::{Address, Openpgp};

/// A message as the list shows it.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        subject,
        from,
        to,
        received_at,
        preview,
        seen,
        flagged,
        has_attachment,
        pgp
    ),
    set(pgp),
    edit(seen)
)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    id: String,
    thread_id: String,
    subject: String,
    from: Vec<Address>,
    to: Vec<Address>,
    received_at: String,
    preview: String,
    seen: bool,
    flagged: bool,
    has_attachment: bool,
    /// `encrypted` or `signed` for `OpenPGP` mail (PGP/MIME, or an armoured
    /// block in the text), `null` for anything else.
    pgp: Option<&'static str>,
}

impl Summary {
    /// The properties of a message a summary is read from.
    pub(crate) fn props() -> [&'static str; 11] {
        [
            "threadId",
            "subject",
            "from",
            "to",
            "receivedAt",
            "preview",
            "keywords",
            "hasAttachment",
            "mailboxIds",
            "size",
            "header:Content-Type:asRaw",
        ]
    }

    pub(crate) fn read(email: &Value) -> Option<Summary> {
        let fields = Fields::new(email);
        Some(Summary {
            id: fields.text("id")?.to_string(),
            thread_id: fields.owned("threadId"),
            subject: fields.owned("subject"),
            from: Address::list(email.get("from")),
            to: Address::list(email.get("to")),
            received_at: fields.owned("receivedAt"),
            preview: fields.owned("preview"),
            seen: Self::keyword(email, "$seen"),
            flagged: Self::keyword(email, "$flagged"),
            has_attachment: fields.flag("hasAttachment").unwrap_or(false),
            pgp: Openpgp::kind(
                Self::raw_header(email, "Content-Type").unwrap_or(""),
                fields.text("preview").unwrap_or(""),
            ),
        })
    }

    fn keyword(email: &Value, name: &str) -> bool {
        email
            .pointer(&format!("/keywords/{}", name.replace('/', "~1")))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    /// A header asked for as `header:<name>:asRaw`. Stalwart answers it
    /// under `header:<name>`, without the form, so both keys are read.
    pub(crate) fn raw_header<'doc>(email: &'doc Value, name: &str) -> Option<&'doc str> {
        email
            .get(format!("header:{name}:asRaw"))
            .or_else(|| email.get(format!("header:{name}")))
            .and_then(Value::as_str)
    }
}
