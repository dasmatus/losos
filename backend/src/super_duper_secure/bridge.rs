//! The bridge behind one lock. What a person typed is checked before the
//! lock is waited for, so a refusal comes at once.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use losos_secure_chat_core::{
    Bridge as Core, Chat, ChatRef, Contact, Error, Message, Outgoing, Page, Transport, Typed,
};

use super::users_file::UsersFile;

/// What every chat operation on one person's own profile does.
pub struct Bridge<Wire: Transport> {
    /// Serialises every operation; simplex-chat has one active user.
    core: Mutex<Core<Wire, UsersFile>>,
}

impl<Wire: Transport> Bridge<Wire> {
    #[must_use]
    pub fn new(transport: Wire, users_file: PathBuf) -> Bridge<Wire> {
        Bridge {
            core: Mutex::new(Core::new(transport, UsersFile::new(users_file))),
        }
    }

    /// The bridge, even after a panic poisoned the lock.
    fn held(&self) -> MutexGuard<'_, Core<Wire, UsersFile>> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The person's contacts in their own `SimpleX` profile.
    pub(crate) fn contacts(&self, person: &str, shown_name: &str) -> Result<Vec<Contact>, Error> {
        self.held().contacts(person, shown_name)
    }

    /// The person's contacts and groups in their own `SimpleX` profile.
    pub(crate) fn chats(&self, person: &str, shown_name: &str) -> Result<Vec<Chat>, Error> {
        self.held().chats(person, shown_name)
    }

    /// Create a group named `name`; its id and a link members can join with.
    pub(crate) fn create_group(
        &self,
        person: &str,
        shown_name: &str,
        name: &str,
    ) -> Result<(i64, String), Error> {
        let name = Typed::new(name).group_name()?;
        self.held().create_group(person, shown_name, name)
    }

    /// A fresh one-time invitation link; anyone given it can connect once.
    pub(crate) fn invite(&self, person: &str, shown_name: &str) -> Result<String, Error> {
        self.held().invite(person, shown_name)
    }

    /// Connect the person's profile to `link`: a one-time invitation,
    /// contact address or group link.
    pub(crate) fn connect(&self, person: &str, shown_name: &str, link: &str) -> Result<(), Error> {
        let link = Typed::new(link).link()?;
        self.held().connect(person, shown_name, link)
    }

    /// Text messages in `chat`; with `after`, only items after that `itemId`.
    pub(crate) fn messages(
        &self,
        person: &str,
        shown_name: &str,
        chat: ChatRef,
        after: Option<i64>,
    ) -> Result<Vec<Message>, Error> {
        let page = Page::checked(chat, after)?;
        self.held().messages(person, shown_name, page)
    }

    /// Send `text` to `chat`, returning the message as sent.
    pub(crate) fn send(
        &self,
        person: &str,
        shown_name: &str,
        chat: ChatRef,
        text: &str,
    ) -> Result<Message, Error> {
        let message = Outgoing::checked(chat, text)?;
        self.held().send(person, shown_name, message)
    }

    /// Delete a removed person's `SimpleX` user and their line in the file.
    pub(crate) fn forget(&self, person: &str) -> Result<(), Error> {
        self.held().forget(person)
    }
}
