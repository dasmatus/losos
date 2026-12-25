//! One message, opened: its calls, its parts and its HTML.

use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use serde::Serialize;
use serde_json::{json, Value};

use crate::fields::Fields;
use crate::{Address, Answers, Attachment, Limit, Openpgp, Refused, Summary};

/// One message, opened.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(
    summary,
    cc,
    mailbox_ids,
    text,
    has_html,
    attachments,
    autocrypt,
    sent_at
))]
#[serde(rename_all = "camelCase")]
pub struct Message {
    #[serde(flatten)]
    summary: Summary,
    cc: Vec<Address>,
    reply_to: Vec<Address>,
    mailbox_ids: Vec<String>,
    /// The plain text body, joined.
    text: String,
    /// Whether there is an HTML body to show in the frame.
    has_html: bool,
    attachments: Vec<Attachment>,
    /// The raw `Autocrypt:` header, which a key is learned from; not for
    /// the page.
    #[serde(skip)]
    autocrypt: Option<String>,
    /// When the sender says they sent it, RFC 3339; Autocrypt's clock.
    #[serde(skip)]
    sent_at: Option<String>,
}

impl Message {
    /// The calls that open message `id`: its parts, and with `mark_read`,
    /// the `$seen` keyword. The LosOS companion opens without marking, so a
    /// message an AI tool read still waits for its person.
    #[must_use]
    pub fn calls(account: &str, id: &str, mark_read: bool) -> Vec<Value> {
        let mut props: Vec<&str> = Summary::props().to_vec();
        props.extend([
            "cc",
            "replyTo",
            "textBody",
            "htmlBody",
            "attachments",
            "bodyValues",
            "sentAt",
            "header:Autocrypt:asRaw",
        ]);
        let mut calls = vec![json!(["Email/get", {
            "accountId": account,
            "ids": [id],
            "properties": props,
            "fetchTextBodyValues": true,
            "maxBodyValueBytes": Limit::Body.value(),
        }, "g"])];
        if mark_read {
            calls.push(json!(["Email/set", {
                "accountId": account,
                "update": { id: { "keywords/$seen": true } },
            }, "s"]));
        }
        calls
    }

    /// # Errors
    /// When the message is not there, or the answer is something else.
    pub fn read(resp: &Value, marked_read: bool) -> Result<Message, Refused> {
        let email = Answers::new(resp).email()?;
        let fields = Fields::new(email);
        let mut summary = Summary::read(email).ok_or_else(|| Refused::odd("Email/get item"))?;
        // Opened by its person: the second call marked it read.
        *summary.seen_mut() |= marked_read;
        let has_html = fields.list("htmlBody").is_some_and(|parts| {
            parts
                .iter()
                .any(|p| Fields::new(p).text("type") == Some("text/html"))
        });
        let attachments = fields
            .list("attachments")
            .map_or_default(|a| a.iter().filter_map(Attachment::read).collect());
        let mut mailbox_ids = fields.names("mailboxIds").unwrap_or_default();
        mailbox_ids.sort();
        let text = Self::joined(email, "textBody");
        if summary.pgp().is_none() {
            summary.set_pgp(Openpgp::kind("", &text));
        }
        Ok(Message {
            summary,
            cc: Address::list(email.get("cc")),
            reply_to: Address::list(email.get("replyTo")),
            mailbox_ids,
            text,
            has_html,
            attachments,
            autocrypt: Summary::raw_header(email, "Autocrypt").map(str::to_string),
            sent_at: fields.text("sentAt").map(str::to_string),
        })
    }

    /// The text of the parts `key` lists, from `bodyValues`.
    fn joined(email: &Value, key: &str) -> String {
        let values = email.get("bodyValues");
        Fields::new(email).list(key).map_or_default(|parts| {
            parts
                .iter()
                .filter_map(|p| {
                    let id = Fields::new(p).text("partId")?;
                    values?.get(id)?.get("value")?.as_str()
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
    }

    #[must_use]
    pub fn html_calls(account: &str, id: &str) -> Vec<Value> {
        vec![json!(["Email/get", {
            "accountId": account,
            "ids": [id],
            "properties": ["htmlBody", "bodyValues"],
            "fetchHTMLBodyValues": true,
            "maxBodyValueBytes": Limit::Body.value(),
        }, "g"])]
    }

    /// The message's HTML, ready for the frame: links open in a new tab,
    /// because a sandboxed frame cannot navigate itself or the page.
    /// # Errors
    /// When the message is not there.
    pub fn read_html(resp: &Value) -> Result<String, Refused> {
        Ok(format!(
            "<!doctype html><meta charset=\"utf-8\"><base target=\"_blank\">{}",
            Self::joined(Answers::new(resp).email()?, "htmlBody")
        ))
    }

    /// Ask for the blob of the whole message as it arrived.
    #[must_use]
    pub fn blob_calls(account: &str, id: &str) -> Vec<Value> {
        vec![json!(["Email/get", {
            "accountId": account,
            "ids": [id],
            "properties": ["blobId"],
        }, "g"])]
    }

    /// # Errors
    /// When the message is not there.
    pub fn read_blob(resp: &Value) -> Result<String, Refused> {
        Answers::new(resp)
            .of("Email/get", "g")?
            .pointer("/list/0/blobId")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| Refused::no_message(404))
    }
}
