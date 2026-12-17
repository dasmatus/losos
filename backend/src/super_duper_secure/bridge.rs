//! The bridge: one simplex-chat, one `SimpleX` profile per person, every
//! operation serialised on one lock.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use serde_json::{json, Value};

use super::{Answer, Chat, Contact, Error, Reply, Transport, Typed};

/// What every chat operation on one person's own profile does.
pub struct Bridge<T: Transport> {
    pub(super) transport: T,
    pub(super) users_file: PathBuf,
    /// Serialises every operation; simplex-chat has one active user.
    pub(super) lock: Mutex<()>,
}

impl<T: Transport> Bridge<T> {
    #[must_use]
    pub fn new(transport: T, users_file: PathBuf) -> Bridge<T> {
        Bridge {
            transport,
            users_file,
            lock: Mutex::new(()),
        }
    }

    /// The person's contacts in their own `SimpleX` profile.
    pub(crate) fn contacts(&self, person: &str, shown_name: &str) -> Result<Vec<Contact>, Error> {
        let _guard = self.lock.held();
        let user_id = self.active_user(person, shown_name)?;
        let resp = self.user_cmd(user_id, &format!("/_contacts {user_id}"), &["contactsList"])?;
        Reply(&resp).contacts()
    }

    /// The person's contacts and groups in their own `SimpleX` profile.
    pub(crate) fn chats(&self, person: &str, shown_name: &str) -> Result<Vec<Chat>, Error> {
        let _guard = self.lock.held();
        let user_id = self.active_user(person, shown_name)?;
        let contacts_resp =
            self.user_cmd(user_id, &format!("/_contacts {user_id}"), &["contactsList"])?;
        let groups_resp =
            self.user_cmd(user_id, &format!("/_groups {user_id}"), &["groupsList"])?;
        let mut chats = Reply(&contacts_resp)
            .contacts()?
            .into_iter()
            .map(|c| Chat {
                kind: "contact".into(),
                id: c.id,
                name: c.name,
                ready: c.ready,
            })
            .collect::<Vec<_>>();
        chats.extend(Reply(&groups_resp).groups()?);
        Ok(chats)
    }

    /// Create a group named `name` in the person's profile; returns
    /// its id and a group link members can join with (`member` role).
    /// `name` is checked first: 1..=64 characters, no control
    /// characters. The profile sent to `SimpleX` is JSON-escaped.
    pub(crate) fn create_group(
        &self,
        person: &str,
        shown_name: &str,
        name: &str,
    ) -> Result<(i64, String), Error> {
        Typed(name).group_name()?;
        let _guard = self.lock.held();
        let user_id = self.active_user(person, shown_name)?;
        let payload = serde_json::to_string(&json!({
            "displayName": name,
            "fullName": "",
        }))
        .map_err(|_| Error::SimpleX("json".into()))?;
        let created = self.user_cmd(
            user_id,
            &format!("/_group {user_id} {payload}"),
            &["groupCreated"],
        )?;
        let group_id = created
            .get("groupInfo")
            .and_then(|g| g.get("groupId"))
            .and_then(Value::as_i64)
            .ok_or_else(|| Error::SimpleX("no group id in answer".into()))?;
        let linked = self.user_cmd(
            user_id,
            &format!("/_create link #{group_id} member"),
            &["groupLinkCreated"],
        )?;
        let conn = linked
            .get("groupLink")
            .and_then(|l| l.get("connLinkContact"))
            .ok_or_else(|| Error::SimpleX("no group link in answer".into()))?;
        let link = conn
            .get("connShortLink")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                conn.get("connFullLink")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
            })
            .ok_or_else(|| Error::SimpleX("no group link in answer".into()))?;
        Ok((group_id, link.to_string()))
    }
}

impl<T: Transport> Bridge<T> {
    /// Under `lock`. The person's `SimpleX` user id (the user is made
    /// first if the map has none; the profile's display name is
    /// `shown_name`, JSON-escaped); the caller then runs per-user
    /// commands, each preceded by `/_user`.
    pub(super) fn active_user(&self, person: &str, shown_name: &str) -> Result<i64, Error> {
        if person.is_empty() {
            return Err(Error::Invalid("person must not be empty".into()));
        }
        let users_file = UsersFile(&self.users_file);
        let mut users = users_file.read()?;
        if let Some(user_id) = users.get(person).copied() {
            Ok(user_id)
        } else {
            let payload = serde_json::to_string(&json!({
                "profile": { "displayName": shown_name, "fullName": "" },
                "pastTimestamp": false,
            }))
            .map_err(|_| Error::SimpleX("json".into()))?;
            let resp = Answer(self.transport.call(&format!("/_create user {payload}"))?)
                .expect(&["activeUser"])?;
            let user_id = resp
                .get("user")
                .and_then(|u| u.get("userId"))
                .and_then(Value::as_i64)
                .ok_or_else(|| Error::SimpleX("no user id in answer".into()))?;
            users.insert(person.to_string(), user_id);
            users_file.save(&users)?;
            Ok(user_id)
        }
    }

    /// `/_user <user_id>`, then `cmd`, answer checked against `wanted`.
    pub(super) fn user_cmd(
        &self,
        user_id: i64,
        cmd: &str,
        wanted: &[&str],
    ) -> Result<Value, Error> {
        Answer(self.transport.call(&format!("/_user {user_id}"))?).expect(&["activeUser"])?;
        Answer(self.transport.call(cmd)?).expect(wanted)
    }
}

/// The person to `SimpleX` user id map, kept in one file.
pub(super) struct UsersFile<'path>(pub(super) &'path Path);

impl UsersFile<'_> {
    /// The map; empty when the file is missing or blank.
    pub(super) fn read(&self) -> Result<BTreeMap<String, i64>, Error> {
        let text = match std::fs::read_to_string(self.0) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(_) => return Err(Error::Storage),
        };
        if text.trim().is_empty() {
            return Ok(BTreeMap::new());
        }
        serde_json::from_str(&text).map_err(|_| Error::Storage)
    }

    /// Writes the map atomically, mode 0600.
    pub(super) fn save(&self, users: &BTreeMap<String, i64>) -> Result<(), Error> {
        let content = serde_json::to_vec(users).map_err(|_| Error::Storage)?;
        crate::io_backend::atomic_write_secret(self.0, &content).map_err(|_| Error::Storage)
    }
}

/// A lock that is taken even after a panic poisoned it.
pub(super) trait Held<T> {
    /// The guard, poisoned or not.
    fn held(&self) -> MutexGuard<'_, T>;
}

impl<T> Held<T> for Mutex<T> {
    fn held(&self) -> MutexGuard<'_, T> {
        self.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
