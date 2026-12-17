//! `SimpleX` answers to contacts, groups and messages.

use serde_json::Value;

use super::{Chat, Contact, Error, Message};

/// What `memberStatus` says about the person's place in a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Membership {
    /// `connected`, `complete` or `creator`: can read and send.
    Active,
    /// Invited, accepted, announced, left, removed and the rest.
    Waiting,
}

impl Membership {
    /// The membership `SimpleX`'s `memberStatus` string stands for.
    pub(super) fn from_status(status: &str) -> Membership {
        match status {
            "connected" | "complete" | "creator" => Membership::Active,
            _ => Membership::Waiting,
        }
    }
}

/// A `SimpleX` answer whose shape is already checked.
#[derive(Clone, Copy)]
pub(super) struct Reply<'answer>(pub(super) &'answer Value);

impl<'answer> Reply<'answer> {
    /// The text at `path`, the first non-empty one of `paths`.
    pub(super) fn text_at(self, paths: &[&[&str]]) -> Option<&'answer str> {
        paths.iter().find_map(|path| {
            path.iter()
                .try_fold(self.0, |v, key| v.get(key))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
        })
    }

    /// `contactsList` as contacts.
    pub(super) fn contacts(self) -> Result<Vec<Contact>, Error> {
        let list = self.0.get("contacts").and_then(Value::as_array);
        let list = list.ok_or_else(|| Error::SimpleX("no contacts in answer".into()))?;
        Ok(list
            .iter()
            .filter_map(|c| {
                let id = c.get("contactId").and_then(Value::as_i64)?;
                let entry = Reply(c);
                let name = entry.text_at(&[&["localDisplayName"]]).unwrap_or("");
                let status = entry.text_at(&[&["activeConn", "connStatus", "type"]]);
                Some(Contact {
                    id,
                    name: name.into(),
                    ready: status == Some("ready"),
                })
            })
            .collect())
    }

    /// `groupsList` as chats.
    pub(super) fn groups(self) -> Result<Vec<Chat>, Error> {
        let list = self.0.get("groups").and_then(Value::as_array);
        let list = list.ok_or_else(|| Error::SimpleX("no groups in answer".into()))?;
        Ok(list
            .iter()
            .filter_map(|g| {
                let id = g.get("groupId").and_then(Value::as_i64)?;
                let entry = Reply(g);
                let name =
                    entry.text_at(&[&["groupProfile", "displayName"], &["localDisplayName"]]);
                let status = entry
                    .text_at(&[&["membership", "memberStatus"]])
                    .unwrap_or("");
                let ready = Membership::from_status(status) == Membership::Active;
                Some(Chat {
                    kind: "group".into(),
                    id,
                    name: name.unwrap_or("").into(),
                    ready,
                })
            })
            .collect())
    }

    /// The contact's name in a direct chat's `chatInfo`, or empty.
    pub(super) fn contact_name(self) -> String {
        let name = self.text_at(&[
            &["chatInfo", "contact", "localDisplayName"],
            &["chatInfo", "contact", "profile", "displayName"],
        ]);
        name.unwrap_or("").to_string()
    }

    /// A text chat item as a message; `None` for anything else.
    pub(super) fn message(self) -> Option<Message> {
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
        Some(Message {
            id: meta.get("itemId")?.as_i64()?,
            at: meta.get("itemTs")?.as_str()?.to_string(),
            mine,
            from: from.unwrap_or("").to_string(),
            text: text.to_string(),
        })
    }

    /// The message inside a `newChatItems` entry.
    pub(super) fn sent_message(self) -> Option<Message> {
        Reply(self.0.get("chatItem")?).message()
    }
}
