//! Invitations, links, messages and sending, on the person's own profile.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{json, Value};

use crate::parse::Reply;
use crate::{Bridge, ChatRef, Error, Limit, Link, Message, Outgoing, Page, Transport, Users};

impl<Wire: Transport, Kept: Users> Bridge<Wire, Kept> {
    /// A fresh one-time invitation link for the person; anyone given it
    /// can connect once.
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn invite(&mut self, person: &str, shown_name: &str) -> Result<String, Error> {
        let user_id = self.active_user(person, shown_name)?;
        let resp = self.user_cmd(user_id, &format!("/_connect {user_id}"), &["invitation"])?;
        resp.get("connLinkInvitation")
            .and_then(|conn| Reply::new(conn).conn_link())
            .ok_or_else(|| Error::SimpleX("no invitation link".into()))
    }

    /// Connect the person's profile to `link`: a one-time invitation,
    /// contact address or group link.
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn connect(&mut self, person: &str, shown_name: &str, link: Link<'_>) -> Result<(), Error> {
        let user_id = self.active_user(person, shown_name)?;
        self.user_cmd(
            user_id,
            &format!("/connect {}", link.value()),
            &["sentConfirmation", "contactAlreadyExists", "sentInvitation"],
        )?;
        Ok(())
    }

    /// The text messages of `page`, from the person's own profile alone.
    /// [`Message::from`] is empty for the ones they sent.
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn messages(
        &mut self,
        person: &str,
        shown_name: &str,
        page: Page,
    ) -> Result<Vec<Message>, Error> {
        let (chat, after) = page.into_parts();
        let user_id = self.active_user(person, shown_name)?;
        let count = Limit::MessagesPerPage.most();
        let pagination = match after {
            Some(after) => format!("after={after} count={count}"),
            None => format!("count={count}"),
        };
        let resp = self.user_cmd(
            user_id,
            &format!("/_get chat {chat} {pagination}"),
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
            .filter_map(|item| Reply::new(item).message())
            .collect();
        if matches!(chat, ChatRef::Contact(_)) {
            let contact_name = Reply::new(chat_resp).contact_name();
            for message in &mut messages {
                if !message.mine() && message.from().is_empty() {
                    message.from_mut().clone_from(&contact_name);
                }
            }
        }
        Ok(messages)
    }

    /// Send a message, returning it as sent.
    ///
    /// # Errors
    /// `SimpleX` or the users file fails.
    pub fn send(
        &mut self,
        person: &str,
        shown_name: &str,
        message: Outgoing<'_>,
    ) -> Result<Message, Error> {
        let (chat, text) = message.into_parts();
        let user_id = self.active_user(person, shown_name)?;
        let payload = serde_json::to_string(&json!([{
            "msgContent": { "type": "text", "text": text },
        }]))
        .map_err(|_| Error::SimpleX("json".into()))?;
        let resp = self.user_cmd(
            user_id,
            &format!("/_send {chat} json {payload}"),
            &["newChatItems"],
        )?;
        let chat_items = resp
            .get("chatItems")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::SimpleX("no chat items in answer".into()))?;
        chat_items
            .iter()
            .find_map(|item| Reply::new(item).sent_message())
            .ok_or_else(|| Error::SimpleX("no message in answer".into()))
    }
}
