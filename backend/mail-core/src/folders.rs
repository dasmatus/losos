//! A person's folders: asking for them, reading them, finding one.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use serde::Serialize;
use serde_json::{json, Value};

use crate::fields::Fields;
use crate::{Answers, Refused};

/// One folder.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get(id, name, role, parent_id, unread))]
#[serde(rename_all = "camelCase")]
pub struct Mailbox {
    id: String,
    name: String,
    /// `inbox`, `drafts`, `sent`, `junk`, `trash`, `archive`, or `null`.
    role: Option<String>,
    /// The folder it sits in, or `null` at the top. A person's own
    /// folders nest (backend/plugins/mail); LosOS Mail's stay at the top.
    parent_id: Option<String>,
    total: u64,
    unread: u64,
}

impl Mailbox {
    /// The folder mail a moderator holds goes to (`crate::moderation` in
    /// lososd). It has no JMAP role, so it is found by name, and the page
    /// never lists it.
    #[must_use]
    pub fn quarantine_name() -> &'static str {
        "Quarantine"
    }

    fn is_quarantine(&self) -> bool {
        self.role.is_none() && self.name == Mailbox::quarantine_name()
    }

    /// Where it sorts in the folder list: the inbox first, the bin last.
    fn rank(&self) -> u8 {
        match self.role.as_deref() {
            Some("inbox") => 0,
            Some("drafts") => 1,
            Some("sent") => 2,
            Some("archive") => 3,
            Some("junk") => 5,
            Some("trash") => 6,
            _ => 4,
        }
    }

    fn read(answer: &Value) -> Option<Mailbox> {
        let fields = Fields::new(answer);
        Some(Mailbox {
            id: fields.text("id")?.to_string(),
            name: fields.text("name")?.to_string(),
            role: fields.text("role").map(str::to_string),
            parent_id: fields.text("parentId").map(str::to_string),
            total: fields.number("totalEmails").unwrap_or(0),
            unread: fields.number("unreadEmails").unwrap_or(0),
        })
    }
}

/// All of a person's folders, in the order the page lists them.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(names(value), get)]
pub struct Folders(Vec<Mailbox>);

impl Folders {
    pub(crate) fn call(account: &str) -> Value {
        json!(["Mailbox/get", {
            "accountId": account,
            "properties": ["name", "role", "totalEmails", "unreadEmails", "parentId", "sortOrder"],
        }, "m"])
    }

    #[must_use]
    pub fn calls(account: &str) -> Vec<Value> {
        vec![Folders::call(account)]
    }

    /// Stalwart makes no Archive of its own: make one, then read the
    /// folders again in the same request.
    #[must_use]
    pub fn archive_calls(account: &str) -> Vec<Value> {
        vec![
            json!(["Mailbox/set", {
                "accountId": account,
                "create": { "a": { "name": "Archive", "role": "archive" } },
            }, "s"]),
            Folders::call(account),
        ]
    }

    /// Make the Quarantine folder, then read the folders again.
    #[must_use]
    pub fn quarantine_calls(account: &str) -> Vec<Value> {
        vec![
            json!(["Mailbox/set", {
                "accountId": account,
                "create": { "q": { "name": Mailbox::quarantine_name() } },
            }, "s"]),
            Folders::call(account),
        ]
    }

    /// # Errors
    /// When the server refused, or answered something else.
    pub fn read(resp: &Value) -> Result<Folders, Refused> {
        let list = Fields::new(Answers::new(resp).of("Mailbox/get", "m")?)
            .list("list")
            .ok_or_else(|| Refused::odd("Mailbox/get list"))?;
        let mut boxes: Vec<Mailbox> = list.iter().filter_map(Mailbox::read).collect();
        boxes.sort_by(|a, b| {
            a.rank()
                .cmp(&b.rank())
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(Folders(boxes))
    }

    /// The id of the mailbox with `role`.
    #[must_use]
    pub fn with_role(&self, role: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|m| m.role.as_deref() == Some(role))
            .map(|m| m.id.as_str())
    }

    /// The id of the Quarantine folder.
    #[must_use]
    pub fn quarantine(&self) -> Option<&str> {
        self.0
            .iter()
            .find(|m| m.is_quarantine())
            .map(|m| m.id.as_str())
    }

    /// The folders the page lists: every one but Quarantine.
    #[must_use]
    pub fn listed(mut self) -> Vec<Mailbox> {
        self.0.retain(|m| !m.is_quarantine());
        self.0
    }
}
