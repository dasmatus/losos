//! What the Mail page does with a person's mailbox, one call at a time.

use alloc::{string::String, vec::Vec};

use serde_json::Value;

use crate::{
    Answers, Between, Change, Deletion, Folders, Id, Login, Message, Page, Refused, Request,
    Summary, Transport,
};

/// One person's mailbox: every call here is made as them.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub struct Session<'wire> {
    transport: &'wire dyn Transport,
    login: Login,
    /// Their JMAP account id.
    account: String,
}

impl<'wire> Session<'wire> {
    #[must_use]
    pub fn new(transport: &'wire dyn Transport, login: Login, account: String) -> Session<'wire> {
        Session {
            transport,
            login,
            account,
        }
    }

    pub(crate) fn call(&self, calls: &[Value]) -> Result<Value, Refused> {
        let resp = self
            .transport
            .send(&Request::jmap(&self.login, &Answers::envelope(calls)))?;
        if resp.status() != 200 {
            tracing::warn!(
                status = resp.status(),
                "the mail server refused a JMAP request"
            );
            return Err(Refused::odd("JMAP status"));
        }
        resp.json("JMAP JSON")
    }

    /// Every folder, the Archive made if there was none.
    /// # Errors
    /// When the server does not answer or refuses.
    pub fn folders(&self) -> Result<Folders, Refused> {
        let folders = Folders::read(&self.call(&Folders::calls(&self.account))?)?;
        if folders.with_role("archive").is_some() {
            return Ok(folders);
        }
        Folders::read(&self.call(&Folders::archive_calls(&self.account))?)
    }

    /// Move message `id` into Quarantine, making the folder the first time.
    /// Nothing of the message is read.
    /// # Errors
    /// When the server does not answer or refuses.
    pub fn hold(&self, id: Id<'_>) -> Result<(), Refused> {
        let mut folders = self.folders()?;
        if folders.quarantine().is_none() {
            folders = Folders::read(&self.call(&Folders::quarantine_calls(&self.account))?)?;
        }
        let quarantine = folders
            .quarantine()
            .ok_or_else(|| Refused::odd("no Quarantine"))?;
        self.change(id, &Change::to_folder(quarantine))
    }

    /// Move a held message back to the inbox.
    /// # Errors
    /// When the server does not answer or refuses.
    pub fn release(&self, id: Id<'_>) -> Result<(), Refused> {
        let folders = self.folders()?;
        let inbox = folders
            .with_role("inbox")
            .ok_or_else(|| Refused::odd("no Inbox"))?;
        self.change(id, &Change::to_folder(inbox))
    }

    /// # Errors
    /// When the server does not answer or refuses.
    pub fn list(
        &self,
        mailbox: Id<'_>,
        query: Option<&str>,
        position: usize,
    ) -> Result<Page, Refused> {
        let calls = Page::calls(&self.account, mailbox.as_str(), query, position);
        Page::read(&self.call(&calls)?, position)
    }

    /// # Errors
    /// When the message is not there, or the server does not answer.
    pub fn message(&self, id: Id<'_>, mark_read: bool) -> Result<Message, Refused> {
        let calls = Message::calls(&self.account, id.as_str(), mark_read);
        Message::read(&self.call(&calls)?, mark_read)
    }

    /// The message's HTML, as a document for the page's frame.
    /// # Errors
    /// When the message is not there, or the server does not answer.
    pub fn html(&self, id: Id<'_>) -> Result<String, Refused> {
        Message::read_html(&self.call(&Message::html_calls(&self.account, id.as_str()))?)
    }

    /// The whole message as it arrived, for the browser to decrypt or check
    /// a signature on.
    /// # Errors
    /// When the message is not there, or the server does not answer.
    pub fn raw(&self, id: Id<'_>) -> Result<Vec<u8>, Refused> {
        let resp = self.call(&Message::blob_calls(&self.account, id.as_str()))?;
        let blob = Message::read_blob(&resp)?;
        self.download(Id::check(&blob)?).map(|(_, bytes)| bytes)
    }

    /// # Errors
    /// When the message is not there, or the server would not change it.
    pub fn change(&self, id: Id<'_>, change: &Change) -> Result<(), Refused> {
        Change::made(&self.call(&change.calls(&self.account, id.as_str()))?)
    }

    /// Move to the bin, or, from the bin, delete for good.
    /// # Errors
    /// When the message is not there, or the server would not delete it.
    pub fn delete(&self, id: Id<'_>) -> Result<(), Refused> {
        let resp = self.call(&Deletion::check_calls(&self.account, id.as_str()))?;
        let mailbox_ids = Deletion::mailbox_ids(&resp)?;
        let folders = self.folders()?;
        let trash = folders
            .with_role("trash")
            .ok_or_else(|| Refused::odd("no Deleted Items"))?;
        if mailbox_ids.iter().any(|m| m == trash) {
            Change::made(&self.call(&Deletion::destroy_calls(&self.account, id.as_str()))?)
        } else {
            self.change(id, &Change::to_folder(trash))
        }
    }

    /// An attachment's type and bytes.
    /// # Errors
    /// When there is no such attachment, or the server does not answer.
    pub fn download(&self, blob: Id<'_>) -> Result<(String, Vec<u8>), Refused> {
        let resp = self.transport.send(&Request::download(
            &self.login,
            &self.account,
            blob.as_str(),
        ))?;
        match resp.status() {
            200 => Ok((resp.content_type().clone(), resp.into_body())),
            404 => Err(Refused::new(404, "no such attachment")),
            _ => Err(Refused::odd("download")),
        }
    }

    /// The newest mail from or to one address.
    /// # Errors
    /// When the server does not answer or refuses.
    pub fn between(&self, between: &Between<'_>) -> Result<Vec<Summary>, Refused> {
        let folders = self.folders()?;
        between.read(&self.call(&between.calls(&self.account, &folders))?)
    }
}
