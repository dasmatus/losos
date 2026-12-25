//! The bridge: one simplex-chat, one `SimpleX` profile per person.

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use serde_json::{json, Value};

use crate::answer::Answer;
use crate::parse::Reply;
use crate::users::UserMap;
use crate::{Chat, Contact, Error, Transport, Users};

/// What every chat operation on one person's own profile does. Each takes
/// the bridge for itself: simplex-chat has one active user, so two at once
/// would answer for each other's.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub struct Bridge<Wire: Transport, Kept: Users> {
    transport: Wire,
    users: Kept,
}

impl<Wire: Transport, Kept: Users> Bridge<Wire, Kept> {
    #[must_use]
    pub fn new(transport: Wire, users: Kept) -> Self {
        Self { transport, users }
    }

    /// The person's contacts in their own `SimpleX` profile.
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn contacts(&mut self, person: &str, shown_name: &str) -> Result<Vec<Contact>, Error> {
        let user_id = self.active_user(person, shown_name)?;
        let resp = self.user_cmd(user_id, &format!("/_contacts {user_id}"), &["contactsList"])?;
        Reply::new(&resp).contacts()
    }

    /// The person's contacts and groups in their own `SimpleX` profile.
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn chats(&mut self, person: &str, shown_name: &str) -> Result<Vec<Chat>, Error> {
        let user_id = self.active_user(person, shown_name)?;
        let contacts_resp =
            self.user_cmd(user_id, &format!("/_contacts {user_id}"), &["contactsList"])?;
        let groups_resp =
            self.user_cmd(user_id, &format!("/_groups {user_id}"), &["groupsList"])?;
        let mut chats = Reply::new(&contacts_resp)
            .contacts()?
            .into_iter()
            .map(|contact| {
                Chat::build()
                    .kind("contact".into())
                    .id(contact.id())
                    .name(contact.name().clone())
                    .ready(contact.ready())
                    .done()
            })
            .collect::<Vec<_>>();
        chats.extend(Reply::new(&groups_resp).groups()?);
        Ok(chats)
    }

    /// The person's `SimpleX` user id (the user is made first if the map
    /// has none; the profile's display name is `shown_name`, JSON-escaped);
    /// the caller then runs per-user commands, each preceded by `/_user`.
    pub(crate) fn active_user(&mut self, person: &str, shown_name: &str) -> Result<i64, Error> {
        if person.is_empty() {
            return Err(Error::Invalid("person must not be empty".into()));
        }
        let mut users = UserMap::load(&self.users)?;
        if let Some(user_id) = users.value().get(person).copied() {
            return Ok(user_id);
        }
        let payload = serde_json::to_string(&json!({
            "profile": { "displayName": shown_name, "fullName": "" },
            "pastTimestamp": false,
        }))
        .map_err(|_| Error::SimpleX("json".into()))?;
        let resp = Answer::new(self.transport.call(&format!("/_create user {payload}"))?)
            .expect(&["activeUser"])?;
        let user_id = resp
            .get("user")
            .and_then(|user| user.get("userId"))
            .and_then(Value::as_i64)
            .ok_or_else(|| Error::SimpleX("no user id in answer".into()))?;
        users.value_mut().insert(person.to_string(), user_id);
        users.keep(&self.users)?;
        Ok(user_id)
    }

    /// `/_user <user_id>`, then `cmd`, answer checked against `wanted`.
    pub(crate) fn user_cmd(
        &mut self,
        user_id: i64,
        cmd: &str,
        wanted: &[&str],
    ) -> Result<Value, Error> {
        Answer::new(self.transport.call(&format!("/_user {user_id}"))?).expect(&["activeUser"])?;
        Answer::new(self.transport.call(cmd)?).expect(wanted)
    }
}
