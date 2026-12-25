//! Sending a draft, step by step.

use alloc::{string::String, vec::Vec};

use crate::{
    Address, Draft, Envelope, PgpBody, Prepared, Refused, Request, Session, Stamp, Submission,
    Uploaded, Written,
};

/// A draft on its way out.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Outgoing<'a> {
    from: Address,
    draft: &'a Draft,
    /// The person's `Autocrypt:` header value, when they have a key.
    autocrypt: Option<&'a str>,
}

impl Session<'_> {
    /// Send a draft. `stamp` is asked only when the box builds the message
    /// itself, for an `OpenPGP` body.
    /// # Errors
    /// When the server does not answer or would not send it.
    pub fn send(
        &self,
        outgoing: &Outgoing<'_>,
        stamp: impl FnOnce() -> Stamp,
    ) -> Result<(), Refused> {
        let draft = outgoing.draft;
        let resp = self.call(&Prepared::calls(
            self.account(),
            draft.in_reply_to().as_deref(),
        ))?;
        let prep = Prepared::read(&resp, outgoing.from.email())?;
        match draft.pgp() {
            None => self.send_written(outgoing, &prep),
            Some(body) => self.send_built(outgoing, &prep, body, stamp),
        }
    }

    /// Hand the files over, then have the server write and send the message.
    fn send_written(&self, outgoing: &Outgoing<'_>, prep: &Prepared) -> Result<(), Refused> {
        let mut draft = outgoing.draft.clone();
        for file in core::mem::take(draft.files_mut()) {
            let resp = self.transport().send(&Request::upload(
                self.login(),
                self.account(),
                file.kind(),
                file.data().clone(),
            ))?;
            draft.attached_mut().push(file.attached(&resp)?);
        }
        let written = Written::build()
            .from(&outgoing.from)
            .draft(&draft)
            .autocrypt(outgoing.autocrypt)
            .done();
        let resp = self.call(&written.calls(self.account(), prep))?;
        Written::sent(&resp, prep.identity().is_none())
    }

    /// Build the message around its `OpenPGP` body, upload and submit it.
    fn send_built(
        &self,
        outgoing: &Outgoing<'_>,
        prep: &Prepared,
        body: &PgpBody,
        stamp: impl FnOnce() -> Stamp,
    ) -> Result<(), Refused> {
        let identity = if let Some(id) = prep.identity() {
            id.clone()
        } else {
            let calls = Submission::identity_calls(self.account(), &outgoing.from);
            Submission::identity(&self.call(&calls)?)?
        };
        let stamp = stamp();
        if matches!(body, PgpBody::Signed { part, .. } if part.contains(stamp.boundary())) {
            return Err(Refused::new(400, "the signed part cannot be sent as it is"));
        }
        let raw = Envelope::build()
            .from(&outgoing.from)
            .to(outgoing.draft.to())
            .cc(outgoing.draft.cc())
            .subject(outgoing.draft.subject())
            .date(stamp.date())
            .message_id(stamp.message_id())
            .in_reply_to(prep.message_id())
            .references(&prep.thread())
            .autocrypt(outgoing.autocrypt)
            .done()
            .to_bytes(body, stamp.boundary());
        let blob = self.upload_message(raw)?;
        let calls = Submission::import_calls(self.account(), &blob, prep.drafts());
        let email = Submission::imported(&self.call(&calls)?)?;
        let calls = Submission::calls(self.account(), &identity, &email, prep);
        Submission::sent(&self.call(&calls)?)
    }

    /// Upload a whole message; its blob id.
    fn upload_message(&self, raw: Vec<u8>) -> Result<String, Refused> {
        let resp = self.transport().send(&Request::upload(
            self.login(),
            self.account(),
            "message/rfc822",
            raw,
        ))?;
        Uploaded::read(&resp)?.blob().map(String::from)
    }
}
