//! `SimpleX` answers to contacts, groups and messages.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use crate::{Chat, Contact, Error, Message};

/// What `memberStatus` says about the person's place in a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Membership {
    /// `connected`, `complete` or `creator`: can read and send.
    Active,
    /// Invited, accepted, announced, left, removed and the rest.
    Waiting,
}

impl Membership {
    /// The membership `SimpleX`'s `memberStatus` string stands for.
    pub(crate) fn from_status(status: &str) -> Membership {
        match status {
            "connected" | "complete" | "creator" => Membership::Active,
            _ => Membership::Waiting,
        }
    }
}

/// A `SimpleX` answer whose shape is already checked.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Reply<'answer>(&'answer Value);

impl<'answer> Reply<'answer> {
    /// The text at `path`, the first non-empty one of `paths`.
    pub(crate) fn text_at(self, paths: &[&[&str]]) -> Option<&'answer str> {
        paths.iter().find_map(|path| {
            path.iter()
                .try_fold(self.0, |value, key| value.get(key))
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
        })
    }

    /// `contactsList` as contacts.
    pub(crate) fn contacts(self) -> Result<Vec<Contact>, Error> {
        let list = self.0.get("contacts").and_then(Value::as_array);
        let list = list.ok_or_else(|| Error::SimpleX("no contacts in answer".into()))?;
        Ok(list
            .iter()
            .filter_map(|contact| {
                let id = contact.get("contactId").and_then(Value::as_i64)?;
                let entry = Reply(contact);
                let name = entry.text_at(&[&["localDisplayName"]]).unwrap_or("");
                let status = entry.text_at(&[&["activeConn", "connStatus", "type"]]);
                Some(
                    Contact::build()
                        .id(id)
                        .name(name.into())
                        .ready(status == Some("ready"))
                        .done(),
                )
            })
            .collect())
    }

    /// `groupsList` as chats.
    pub(crate) fn groups(self) -> Result<Vec<Chat>, Error> {
        let list = self.0.get("groups").and_then(Value::as_array);
        let list = list.ok_or_else(|| Error::SimpleX("no groups in answer".into()))?;
        Ok(list
            .iter()
            .filter_map(|group| {
                let id = group.get("groupId").and_then(Value::as_i64)?;
                let entry = Reply(group);
                let name =
                    entry.text_at(&[&["groupProfile", "displayName"], &["localDisplayName"]]);
                let status = entry
                    .text_at(&[&["membership", "memberStatus"]])
                    .unwrap_or("");
                let ready = Membership::from_status(status) == Membership::Active;
                Some(
                    Chat::build()
                        .kind("group".into())
                        .id(id)
                        .name(name.unwrap_or("").into())
                        .ready(ready)
                        .done(),
                )
            })
            .collect())
    }

    /// The contact's name in a direct chat's `chatInfo`, or empty.
    pub(crate) fn contact_name(self) -> String {
        let name = self.text_at(&[
            &["chatInfo", "contact", "localDisplayName"],
            &["chatInfo", "contact", "profile", "displayName"],
        ]);
        name.unwrap_or("").to_string()
    }

    /// A text chat item as a message; `None` for anything else.
    pub(crate) fn message(self) -> Option<Message> {
        let item = self.0;
        let direction = item.get("chatDir")?;
        let mine = match direction.get("type")?.as_str()? {
            "directSnd" | "groupSnd" => true,
            "directRcv" | "groupRcv" => false,
            _ => return None,
        };
        let content = item.get("content")?;
        let content_type = content.get("type").and_then(Value::as_str)?;
        if content_type != "sndMsgContent" && content_type != "rcvMsgContent" {
            return None;
        }
        let body = content.get("msgContent")?;
        if body.get("type").and_then(Value::as_str) != Some("text") {
            return None;
        }
        let meta = item.get("meta")?;
        let text = body.get("text").and_then(Value::as_str);
        let text = text.or_else(|| meta.get("itemText").and_then(Value::as_str))?;
        let member: [&[&str]; 2] = [
            &["groupMember", "memberProfile", "displayName"],
            &["groupMember", "localDisplayName"],
        ];
        let from = if mine {
            None
        } else {
            Reply(direction).text_at(&member)
        };
        Some(
            Message::build()
                .id(meta.get("itemId")?.as_i64()?)
                .at(meta.get("itemTs")?.as_str()?.to_string())
                .mine(mine)
                .from(from.unwrap_or("").to_string())
                .text(text.to_string())
                .done(),
        )
    }

    /// The link in a connection's links: `connShortLink`, or `connFullLink`
    /// when there is no short one.
    pub(crate) fn conn_link(self) -> Option<String> {
        self.text_at(&[&["connShortLink"], &["connFullLink"]])
            .map(ToString::to_string)
    }

    /// The message inside a `newChatItems` entry.
    pub(crate) fn sent_message(self) -> Option<Message> {
        Reply(self.0.get("chatItem")?).message()
    }
}
