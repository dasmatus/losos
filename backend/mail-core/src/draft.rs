//! A message the person wrote, read from what the page sent.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde_json::Value;

use crate::fields::Fields;
use crate::{Address, Attachment, Id, Limit, PgpBody, Refused, Upload};

/// A message the person wrote.
#[derive(Debug, Clone, PartialEq, Default, losos_fields::Fields)]
#[fields(get, edit(files, attached), with)]
pub struct Draft {
    to: Vec<String>,
    cc: Vec<String>,
    subject: String,
    text: String,
    /// The id of the message this answers, for the threading headers.
    in_reply_to: Option<String>,
    /// An OpenPGP/MIME body the browser made, in place of `text`.
    pgp: Option<PgpBody>,
    /// Files to attach, as the page sent them.
    files: Vec<Upload>,
    /// The same files once the server holds them, which is what the
    /// message points at.
    attached: Vec<Attachment>,
}

impl Draft {
    /// `POST /api/mail/send`'s body: `to`, `cc` (lists or comma-separated
    /// strings), `subject`, `text`, `inReplyTo`.
    /// # Errors
    /// When a field is not one mail can be sent with.
    pub fn parse(doc: &Value) -> Result<Draft, Refused> {
        let fields = Fields::new(doc);
        let to = Self::strings(doc, "to");
        let cc = Self::strings(doc, "cc");
        Self::check_recipients(&to, &cc)?;
        let subject = fields.text("subject").unwrap_or("").trim().to_string();
        if subject.len() > Limit::Subject.value() || subject.contains(['\r', '\n']) {
            return Err(Refused::new(
                400,
                "the subject is one line of at most 900 characters",
            ));
        }
        let text = fields.owned("text");
        if text.len() > Limit::Body.value() {
            return Err(Refused::new(400, "the message is longer than 1 MiB"));
        }
        let in_reply_to = fields.text("inReplyTo").filter(|s| !s.is_empty());
        if let Some(id) = in_reply_to {
            Id::check(id)?;
        }
        let pgp = match doc.get("pgp") {
            None | Some(Value::Null) => None,
            Some(p) => Some(PgpBody::parse(p)?),
        };
        let files = Upload::list(doc)?;
        if pgp.is_some() && !files.is_empty() {
            return Err(Refused::new(
                400,
                "an OpenPGP message carries its files inside the encrypted or signed part",
            ));
        }
        Ok(Draft {
            to,
            cc,
            subject,
            text,
            in_reply_to: in_reply_to.map(str::to_string),
            pgp,
            files,
            attached: Vec::new(),
        })
    }

    fn strings(doc: &Value, key: &str) -> Vec<String> {
        match doc.get(key) {
            Some(Value::String(s)) => Self::trimmed(s.split([',', ';'])),
            Some(Value::Array(a)) => Self::trimmed(a.iter().filter_map(Value::as_str)),
            _ => Vec::new(),
        }
    }

    fn trimmed<'doc>(parts: impl Iterator<Item = &'doc str>) -> Vec<String> {
        parts
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    }

    fn check_recipients(to: &[String], cc: &[String]) -> Result<(), Refused> {
        if to.is_empty() {
            return Err(Refused::new(400, "add someone to send this to"));
        }
        let most = Limit::Recipients.value();
        if to.len() + cc.len() > most {
            return Err(Refused::new(
                400,
                format!("one message goes to at most {most} people"),
            ));
        }
        match to.iter().chain(cc).find(|a| !Address::valid(a)) {
            Some(bad) => Err(Refused::new(400, format!("{bad} is not an email address"))),
            None => Ok(()),
        }
    }

    /// Mail leaves the box only once an edge carries it (the edge's port 25
    /// and its reputation, not a home connection's), so for now every
    /// recipient has to be someone here.
    /// # Errors
    /// When a recipient is anywhere but in `domain`.
    pub fn local_only(&self, domain: &str) -> Result<(), Refused> {
        let suffix = format!("@{domain}");
        match self
            .to
            .iter()
            .chain(&self.cc)
            .find(|a| !a.to_ascii_lowercase().ends_with(&suffix))
        {
            Some(a) => Err(Refused::new(
                422,
                format!("{a} is not on this box; for now LosOS Mail delivers only to addresses ending in {suffix}"),
            )),
            None => Ok(()),
        }
    }
}
