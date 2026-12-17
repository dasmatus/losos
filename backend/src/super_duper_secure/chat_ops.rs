//! Invitations, links, messages and sending, on the person's own profile.

use serde_json::{json, Value};

use super::{Bridge, ChatRef, Error, Held, Limit, Message, Reply, Transport, Typed};

impl<T: Transport> Bridge<T> {
    /// A fresh one-time invitation link for the person; anyone given it
    /// can connect once. `connShortLink`, or `connFullLink` when there
    /// is no short link.
    pub(crate) fn invite(&self, person: &str, shown_name: &str) -> Result<String, Error> {
        let _guard = self.lock.held();
        let user_id = self.active_user(person, shown_name)?;
        let resp = self.user_cmd(user_id, &format!("/_connect {user_id}"), &["invitation"])?;
        let conn = resp
            .get("connLinkInvitation")
            .ok_or_else(|| Error::SimpleX("no invitation link".into()))?;
        let link = conn
            .get("connShortLink")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                conn.get("connFullLink")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
            })
            .ok_or_else(|| Error::SimpleX("no invitation link".into()))?;
        Ok(link.to_string())
    }

    /// Connect the person's profile to `link`: a one-time invitation,
    /// contact address or group link. `link` is checked before any
    /// command is sent.
    pub(crate) fn connect(&self, person: &str, shown_name: &str, link: &str) -> Result<(), Error> {
        Typed(link).link()?;
        let _guard = self.lock.held();
        let user_id = self.active_user(person, shown_name)?;
        self.user_cmd(
            user_id,
            &format!("/connect {link}"),
            &["sentConfirmation", "contactAlreadyExists", "sentInvitation"],
        )?;
        Ok(())
    }

    /// Text messages in `chat`; with `after`, only items after that
    /// `itemId`. Only conversations in the person's own profile are
    /// reachable. Group messages carry the sender's display name in
    /// `from`; messages this person sent have `from` empty.
    pub(crate) fn messages(
        &self,
        person: &str,
        shown_name: &str,
        chat: ChatRef,
        after: Option<i64>,
    ) -> Result<Vec<Message>, Error> {
        let chat = chat.checked()?;
        if after.is_some_and(|a| a < 0) {
            return Err(Error::Invalid("after must not be negative".into()));
        }
        let _guard = self.lock.held();
        let user_id = self.active_user(person, shown_name)?;
        let count = Limit::MessagesPerPage.most();
        let pagination = match after {
            Some(after) => format!("after={after} count={count}"),
            None => format!("count={count}"),
        };
        let rendered = chat.render();
        let resp = self.user_cmd(
            user_id,
            &format!("/_get chat {rendered} {pagination}"),
            &["apiChat"],
        )?;
        let chat_resp = resp
            .get("chat")
            .ok_or_else(|| Error::SimpleX("no chat in answer".into()))?;
        let items = chat_resp
            .get("chatItems")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::SimpleX("no chat items in answer".into()))?;
        let mut messages: Vec<Message> = items
            .iter()
            .filter_map(|item| Reply(item).message())
            .collect();
        if matches!(chat, ChatRef::Contact(_)) {
            let contact_name = Reply(chat_resp).contact_name();
            if !contact_name.is_empty() {
                for m in &mut messages {
                    if !m.mine && m.from.is_empty() {
                        m.from.clone_from(&contact_name);
                    }
                }
            }
        }
        Ok(messages)
    }

    /// Send `text` to `chat`, returning the message as sent. `text` is
    /// checked before any command is sent: not empty, at most 16000
    /// characters, no NUL.
    pub(crate) fn send(
        &self,
        person: &str,
        shown_name: &str,
        chat: ChatRef,
        text: &str,
    ) -> Result<Message, Error> {
        let chat = chat.checked()?;
        Typed(text).message_text()?;
        let _guard = self.lock.held();
        let user_id = self.active_user(person, shown_name)?;
        let payload = serde_json::to_string(&json!([{
            "msgContent": { "type": "text", "text": text },
        }]))
        .map_err(|_| Error::SimpleX("json".into()))?;
        let rendered = chat.render();
        let resp = self.user_cmd(
            user_id,
            &format!("/_send {rendered} json {payload}"),
            &["newChatItems"],
        )?;
        let chat_items = resp
            .get("chatItems")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::SimpleX("no chat items in answer".into()))?;
        chat_items
            .iter()
            .find_map(|item| Reply(item).sent_message())
            .ok_or_else(|| Error::SimpleX("no message in answer".into()))
    }
}
