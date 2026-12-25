//! Unit tests of the bridge against recorded `SimpleX` answers.

mod answers;
mod forget;
mod groups;
mod links;
mod messages;
mod profiles;
mod users;

use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::parse::Reply;
use crate::*;

/// A recorded simplex-chat answer under `tests/fixtures/simplex`.
#[derive(Clone, Copy)]
pub(super) enum Fixture {
    Invitation,
    ContactsList,
    ApiChat,
    SentConfirmation,
    NewChatItemsSent,
    GroupCreated,
    GroupLinkCreated,
    SentInvitationGroup,
    GroupsList,
    NewChatItemsGroupSent,
    ApiChatGroup,
}

impl Fixture {
    /// The recorded `resp` object.
    pub(super) fn resp(self) -> Value {
        let json = match self {
            Fixture::Invitation => include_str!("../../tests/fixtures/simplex/invitation.json"),
            Fixture::ContactsList => {
                include_str!("../../tests/fixtures/simplex/contactsList.json")
            }
            Fixture::ApiChat => include_str!("../../tests/fixtures/simplex/apiChat.json"),
            Fixture::SentConfirmation => {
                include_str!("../../tests/fixtures/simplex/sentConfirmation.json")
            }
            Fixture::NewChatItemsSent => {
                include_str!("../../tests/fixtures/simplex/newChatItems_sent.json")
            }
            Fixture::GroupCreated => {
                include_str!("../../tests/fixtures/simplex/groupCreated.json")
            }
            Fixture::GroupLinkCreated => {
                include_str!("../../tests/fixtures/simplex/groupLinkCreated.json")
            }
            Fixture::SentInvitationGroup => {
                include_str!("../../tests/fixtures/simplex/sentInvitation_group.json")
            }
            Fixture::GroupsList => include_str!("../../tests/fixtures/simplex/groupsList.json"),
            Fixture::NewChatItemsGroupSent => {
                include_str!("../../tests/fixtures/simplex/newChatItems_group_sent.json")
            }
            Fixture::ApiChatGroup => {
                include_str!("../../tests/fixtures/simplex/apiChat_group.json")
            }
        };
        let doc: Value = serde_json::from_str(json).expect("fixture parses");
        doc.get("resp").cloned().expect("fixture has resp")
    }
}

/// Hands out its replies in order and writes down what it was asked.
#[derive(Clone, Default)]
pub(super) struct MockTransport {
    commands: Arc<Mutex<Vec<String>>>,
    replies: Arc<Mutex<VecDeque<Value>>>,
}

impl MockTransport {
    pub(super) fn new(replies: Vec<Value>) -> MockTransport {
        MockTransport {
            commands: Arc::new(Mutex::new(Vec::new())),
            replies: Arc::new(Mutex::new(replies.into_iter().collect())),
        }
    }

    pub(super) fn recorded(&self) -> Vec<String> {
        self.commands.lock().unwrap().clone()
    }
}

impl Transport for MockTransport {
    fn call(&self, cmd: &str) -> Result<Value, Error> {
        self.commands.lock().unwrap().push(cmd.to_string());
        let reply = self.replies.lock().unwrap().pop_front();
        reply.ok_or_else(|| Error::SimpleX("no mock reply".into()))
    }
}

/// The users document in memory.
#[derive(Clone, Default)]
pub(super) struct Shelf(Arc<Mutex<Option<String>>>);

impl Shelf {
    pub(super) fn with(document: &str) -> Shelf {
        Shelf(Arc::new(Mutex::new(Some(document.to_string()))))
    }

    /// The map as it is kept now.
    pub(super) fn saved(&self) -> BTreeMap<String, i64> {
        let document = self.0.lock().unwrap().clone().unwrap();
        serde_json::from_str(&document).unwrap()
    }
}

impl Users for Shelf {
    fn load(&self) -> Result<Option<String>, Error> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn keep(&self, document: &[u8]) -> Result<(), Error> {
        let document = String::from_utf8(document.to_vec()).unwrap();
        *self.0.lock().unwrap() = Some(document);
        Ok(())
    }
}

/// Answers the tests hand the bridge.
pub(super) struct Fake;

impl Fake {
    pub(super) fn active_user(user_id: i64) -> Value {
        json!({ "type": "activeUser", "user": { "userId": user_id } })
    }

    pub(super) fn active() -> Value {
        json!({ "type": "activeUser" })
    }

    pub(super) fn chat_cmd_error(error_type: &str) -> Value {
        json!({
            "type": "chatCmdError",
            "chatError": {
                "type": "error",
                "errorType": { "type": error_type },
                "message": "SECRET MESSAGE TEXT",
                "displayName": "SECRET DISPLAY NAME",
            },
        })
    }
}
