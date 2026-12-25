//! What the HTTP handlers ask of one person's mailbox. An id from the page
//! is checked before anything else, so a bad one makes no account.

use losos_mail_core::{
    Address, Between, Change, Draft, Id, Mailbox, Message, Outgoing, Page, Refused, Stamp, Summary,
};

use super::Mail;
use crate::people::Person;

impl Mail {
    /// The folders the page lists: every one but Quarantine.
    pub(crate) fn mailboxes(&self, person: &Person) -> Result<Vec<Mailbox>, Refused> {
        Ok(self.session(person)?.folders()?.listed())
    }

    /// Move `person`'s message `id` into Quarantine.
    pub(crate) fn hold(&self, person: &Person, id: &str) -> Result<(), Refused> {
        let id = Id::check(id)?;
        self.session(person)?.hold(id)
    }

    /// Move a held message back to `person`'s inbox.
    pub(crate) fn release(&self, person: &Person, id: &str) -> Result<(), Refused> {
        let id = Id::check(id)?;
        self.session(person)?.release(id)
    }

    pub(crate) fn list(
        &self,
        person: &Person,
        mailbox: &str,
        query: Option<&str>,
        position: usize,
    ) -> Result<Page, Refused> {
        let mailbox = Id::check(mailbox)?;
        self.session(person)?.list(mailbox, query, position)
    }

    pub(crate) fn message(
        &self,
        person: &Person,
        id: &str,
        mark_read: bool,
    ) -> Result<Message, Refused> {
        let id = Id::check(id)?;
        self.session(person)?.message(id, mark_read)
    }

    pub(crate) fn html(&self, person: &Person, id: &str) -> Result<String, Refused> {
        let id = Id::check(id)?;
        self.session(person)?.html(id)
    }

    /// The newest mail in `person`'s own mailbox from or to `address`.
    pub(crate) fn between(&self, person: &Person, address: &str) -> Result<Vec<Summary>, Refused> {
        let between = Between::with(address)?;
        self.session(person)?.between(&between)
    }

    /// Send `draft`. `autocrypt` is the person's `Autocrypt:` header value
    /// when they have a key ([`keys::Autocrypt::header`]).
    pub(crate) fn send(
        &self,
        person: &Person,
        draft: &Draft,
        autocrypt: Option<&str>,
    ) -> Result<(), Refused> {
        let domain = self.live()?.domain();
        draft.local_only(domain)?;
        let outgoing = Outgoing::build()
            .from(Address::new(
                Some(person.display_name().clone()).filter(|name| !name.is_empty()),
                self.address(person.name()).unwrap_or_default(),
            ))
            .draft(draft)
            .autocrypt(autocrypt)
            .done();
        self.session(person)?.send(&outgoing, || {
            let date = chrono::Utc::now().to_rfc2822();
            Stamp::new(Self::random(), Self::random(), domain, date)
        })
    }

    fn random() -> [u8; 16] {
        use ring::rand::SecureRandom;
        let mut bytes = [0u8; 16];
        let _ = ring::rand::SystemRandom::new().fill(&mut bytes);
        bytes
    }

    /// The whole message as it arrived.
    pub(crate) fn raw(&self, person: &Person, id: &str) -> Result<Vec<u8>, Refused> {
        let id = Id::check(id)?;
        self.session(person)?.raw(id)
    }

    pub(crate) fn change(&self, person: &Person, id: &str, change: &Change) -> Result<(), Refused> {
        let id = Id::check(id)?;
        self.session(person)?.change(id, change)
    }

    /// Move to the bin, or, from the bin, delete for good.
    pub(crate) fn delete(&self, person: &Person, id: &str) -> Result<(), Refused> {
        let id = Id::check(id)?;
        self.session(person)?.delete(id)
    }

    /// An attachment's bytes and type.
    pub(crate) fn download(
        &self,
        person: &Person,
        blob: &str,
    ) -> Result<(String, Vec<u8>), Refused> {
        let blob = Id::check(blob)?;
        self.session(person)?.download(blob)
    }
}
