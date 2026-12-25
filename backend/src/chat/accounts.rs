//! The accounts of the box's people: made on first use, signed in for
//! their pages, and signed out when a person is removed.

use losos_chat_core::chat::Named;
use serde_json::{json, Value};

use super::{Chat, ChatError, Inner, Service, Session};
use crate::people::{Listed, Person, LOCKED};

impl Chat {
    /// Make the account of `who` if it is not there yet, and keep its
    /// display name the one LosOS Login has. Remembered per name and
    /// display name, so a page load asks the homeserver nothing it already
    /// said.
    pub(super) fn account(
        &self,
        service: &Service<'_>,
        who: Named<'_>,
    ) -> Result<String, ChatError> {
        let inner = self.inner()?;
        let known = Inner::lock(&inner.accounts).get(who.name).cloned();
        if known.as_deref() == Some(who.shown()) {
            return Ok(service.user_id(who.name));
        }
        let made = service.account(who)?;
        if let Some(status) = made.name_refused {
            tracing::warn!(status, user = %made.user_id, "chat display name not set");
            return Ok(made.user_id);
        }
        Inner::lock(&inner.accounts).insert(who.name.to_string(), who.shown().to_string());
        Ok(made.user_id)
    }

    /// Mint (or refresh the display name of) a LosOS Tag assistant's
    /// Matrix user. Create/edit of a bot calls this so the room list
    /// shows the friendly name before the first reply.
    pub(crate) fn ensure_agent(&self, name: &str, display_name: &str) -> Result<String, ChatError> {
        let service = self.inner()?.service()?;
        self.account(&service, Named { name, display_name })
    }

    /// `GET /api/chat/people`: everyone on the box who can use chat, each
    /// with an account made, so a person can be found and invited before
    /// they ever opened chat. The homeserver's own directory lists only
    /// people who already share a room.
    pub(crate) fn people(&self, everyone: &[Listed]) -> Result<Vec<Value>, ChatError> {
        let service = self.inner()?.service()?;
        let mut out = Vec::new();
        for person in everyone {
            if person.disabled || Self::is_held(&person.groups) {
                continue;
            }
            let who = Named {
                name: &person.name,
                display_name: &person.display_name,
            };
            let user_id = self.account(&service, who)?;
            out.push(json!({ "userId": user_id, "displayName": who.shown() }));
        }
        Ok(out)
    }

    /// `POST /api/chat/session`: make the person's account if it is not
    /// there yet, and sign a device in for them. `device` is the device the
    /// page had, to keep; `device_name` what the page calls itself.
    pub(crate) fn session(
        &self,
        person: &Person,
        device: Option<&str>,
        device_name: Option<&str>,
    ) -> Result<Session, ChatError> {
        let inner = self.inner()?;
        if Self::is_held(&person.groups) {
            return Err(ChatError::held());
        }
        let service = inner.service()?;
        let user_id = self.account(&service, Self::named(person))?;
        let session = service.session(&person.name, &user_id, device, device_name)?;
        let owner = session.owner();
        inner.remember(&session.access_token, owner.clone());
        inner.keep_page_device(&owner)?;
        Ok(session)
    }

    /// `POST /api/chat/openid`: a Matrix OpenID token for the person. Another
    /// box checks it at this one's federation API and learns their chat
    /// address and nothing else; LosOS Repos signs people of other boxes in
    /// that way (`crate::forge::matrix`). It lasts as long as Synapse says.
    pub(crate) fn openid(&self, person: &Person) -> Result<Value, ChatError> {
        let inner = self.inner()?;
        if Self::is_held(&person.groups) {
            return Err(ChatError::held());
        }
        let service = inner.service()?;
        let user_id = self.account(&service, Self::named(person))?;
        service.openid(Self::named(person), &user_id)
    }

    /// Sign every device of a person out of the homeserver: they were
    /// removed from LosOS Login. An account that never used chat has
    /// nothing to sign out.
    pub(crate) fn close(&self, name: &str) -> Result<(), ChatError> {
        let inner = self.inner()?;
        if inner.service()?.sign_out_everywhere(name)? {
            Inner::lock(&inner.owners).clear();
            Inner::lock(&inner.accounts).remove(name);
        }
        Ok(())
    }

    /// The person as the homeserver is told of them.
    pub(super) fn named(person: &Person) -> Named<'_> {
        Named {
            name: &person.name,
            display_name: &person.display_name,
        }
    }

    /// Whether a rule of LosOS Login holds someone in these groups to their
    /// own account.
    pub(super) fn is_held(groups: &[String]) -> bool {
        groups.iter().any(|group| group == LOCKED)
    }
}
