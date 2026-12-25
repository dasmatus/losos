//! The rooms lososd makes and asks about: a repository's, a LosOS Office
//! document's, and those a person is in.

use std::collections::BTreeSet;

use losos_chat_core::chat::Named;
use serde_json::Value;

use super::{Bot, Chat, ChatError, RepoRoom, Service, SharedRoom, UserId};
use crate::office_rooms::{OFFICE_BOT, OFFICE_BOT_NAME};

impl Chat {
    /// Make a room for a repository, as `person` (its administrator; the
    /// caller checked), with LosOS Repos's account in it to post what happens.
    /// Anyone may join the room of a public repository, from any box; the
    /// room of any other is by invitation.
    pub(crate) fn git_room(
        &self,
        person: &crate::people::Person,
        repo: &RepoRoom,
    ) -> Result<String, ChatError> {
        let service = self.inner()?.service()?;
        let user_id = self.account(&service, Self::named(person))?;
        let bot = self.account(&service, Bot::Repos.named())?;
        service.repo_room(&user_id, &bot, repo)
    }

    /// Make an encrypted, private room for a LosOS Office document, as its
    /// owner. Everyone with access to the document is invited at creation,
    /// along with LosOS Office's account, which posts the comment events.
    pub(crate) fn office_room(
        &self,
        owner: &str,
        name: &str,
        topic: &str,
        invite: &[String],
    ) -> Result<String, ChatError> {
        let service = self.inner()?.service()?;
        // The room is made by the document's owner, whose account may not
        // exist yet on a box where no one has used chat before.
        let local = UserId::local(owner);
        let owner = Named {
            name: local,
            display_name: local,
        };
        let owner_id = self.account(&service, owner)?;
        let bot = self.office_bot(&service)?;
        service.office_room(&owner_id, &bot, (name, topic), invite)
    }

    /// LosOS Office's account, made the first time.
    fn office_bot(&self, service: &Service<'_>) -> Result<String, ChatError> {
        let bot = Named {
            name: OFFICE_BOT,
            display_name: OFFICE_BOT_NAME,
        };
        self.account(service, bot)
    }

    /// Invite or remove a member of a document's room as access to the
    /// document is granted or revoked. `as_user` is the room's creator, the
    /// document's owner, whose power level allows both.
    pub(crate) fn office_member(
        &self,
        room: &str,
        as_user: &str,
        member: &str,
        remove: bool,
    ) -> Result<(), ChatError> {
        if member == as_user {
            return Ok(());
        }
        let service = self.inner()?.service()?;
        service.office_member(room, as_user, member, remove)
    }

    /// The people invited to or joined in a document's room, as Matrix IDs.
    /// A sync compares this with who has access to the document now.
    pub(crate) fn office_members(
        &self,
        room: &str,
        as_user: &str,
    ) -> Result<BTreeSet<String>, ChatError> {
        self.inner()?.service()?.office_members(room, as_user)
    }

    /// Post a custom document event as LosOS Office's account.
    pub(crate) fn office_event(
        &self,
        room: &str,
        event_type: &str,
        content: &Value,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let service = inner.service()?;
        let bot = self.office_bot(&service)?;
        let txn = inner.transaction("office");
        let sent = service.send(room, (event_type, &txn), &bot, content)?;
        Service::event_id(sent)
    }

    /// The rooms `name` has joined: what LosOS Tag lets a person read of
    /// the rooms it overhears.
    pub(crate) fn joined_rooms(&self, name: &str) -> Result<BTreeSet<String>, ChatError> {
        self.inner()?.service()?.joined_rooms(name)
    }

    /// The rooms both `viewer` and `other` have joined, for the card a
    /// person's name opens.
    pub(crate) fn shared_rooms(
        &self,
        viewer: &str,
        other: &str,
    ) -> Result<Vec<SharedRoom>, ChatError> {
        self.inner()?.service()?.shared_rooms(viewer, other)
    }
}
