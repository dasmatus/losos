//! Unit tests of the bridge against recorded `SimpleX` answers.

mod answers;
mod forget;
mod groups;
mod links;
mod messages;
mod profiles;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{json, Value};

use super::*;
use std::collections::VecDeque;
use std::sync::Arc;

/// A recorded simplex-chat answer under `backend/tests/fixtures/simplex`.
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
            Fixture::Invitation => include_str!("../../../tests/fixtures/simplex/invitation.json"),
            Fixture::ContactsList => {
                include_str!("../../../tests/fixtures/simplex/contactsList.json")
            }
            Fixture::ApiChat => include_str!("../../../tests/fixtures/simplex/apiChat.json"),
            Fixture::SentConfirmation => {
                include_str!("../../../tests/fixtures/simplex/sentConfirmation.json")
            }
            Fixture::NewChatItemsSent => {
                include_str!("../../../tests/fixtures/simplex/newChatItems_sent.json")
            }
            Fixture::GroupCreated => {
                include_str!("../../../tests/fixtures/simplex/groupCreated.json")
            }
            Fixture::GroupLinkCreated => {
                include_str!("../../../tests/fixtures/simplex/groupLinkCreated.json")
            }
            Fixture::SentInvitationGroup => {
                include_str!("../../../tests/fixtures/simplex/sentInvitation_group.json")
            }
            Fixture::GroupsList => include_str!("../../../tests/fixtures/simplex/groupsList.json"),
            Fixture::NewChatItemsGroupSent => {
                include_str!("../../../tests/fixtures/simplex/newChatItems_group_sent.json")
            }
            Fixture::ApiChatGroup => {
                include_str!("../../../tests/fixtures/simplex/apiChat_group.json")
            }
        };
        let doc: Value = serde_json::from_str(json).expect("fixture parses");
        doc.get("resp").cloned().expect("fixture has resp")
    }
}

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
        self.commands.held().clone()
    }
}

impl Transport for MockTransport {
    fn call(&self, cmd: &str) -> Result<Value, Error> {
        self.commands.held().push(cmd.to_string());
        let mut replies = self.replies.held();
        match replies.pop_front() {
            Some(reply) => Ok(reply),
            None => Err(Error::SimpleX("no mock reply".into())),
        }
    }
}

/// Answers and files the tests hand the bridge.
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

    pub(super) fn users_file(dir: &tempfile::TempDir, map: &str) -> PathBuf {
        let path = dir.path().join("users.json");
        std::fs::write(&path, map).expect("write users file");
        path
    }
}
