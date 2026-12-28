//! An issue and what hangs on it, each with the address of its page.

use crate::tracker::records::{InboxItem, Link, Relation, Ticket};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;
use serde_json::{json, Value};

/// The shapes, given where the pages are (`/repos`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Issues<'a> {
    base: &'a str,
}

impl<'a> Issues<'a> {
    #[must_use]
    pub fn new(base: &'a str) -> Issues<'a> {
        Issues { base }
    }

    fn url(&self, ticket: &Ticket) -> String {
        format!("{}/issues/{}", self.base, ticket.key())
    }

    pub(super) fn value(record: &impl Serialize) -> Value {
        serde_json::to_value(record).unwrap_or(Value::Null)
    }

    #[must_use]
    pub fn issue(&self, ticket: &Ticket) -> Value {
        let mut answer = Self::value(ticket);
        answer["url"] = json!(self.url(ticket));
        answer
    }

    #[must_use]
    pub fn list(&self, tickets: &[Ticket]) -> Vec<Value> {
        tickets.iter().map(|ticket| self.issue(ticket)).collect()
    }

    /// An issue as another one's page names it.
    #[must_use]
    pub fn summary(&self, ticket: &Ticket) -> Value {
        json!({
            "key": ticket.key(), "title": ticket.title(), "state": ticket.state(),
            "priority": ticket.priority(), "assignee": ticket.assignee(), "url": self.url(ticket),
        })
    }

    /// A relation, with the issue at its other end.
    #[must_use]
    pub fn relation(&self, relation: &Relation, other: &Ticket) -> Value {
        json!({ "id": relation.id(), "kind": relation.kind(), "issue": self.summary(other) })
    }

    /// A commit or pull request that names the issue.
    #[must_use]
    pub fn link(&self, link: &Link) -> Value {
        let repo = format!("{}/{}/{}", self.base, link.owner(), link.repo());
        let url = match link.kind().as_str() {
            "pull" => format!("{repo}/pulls/{}", link.target()),
            _ => format!("{repo}/commits?sha={}", link.target()),
        };
        let mut answer = Self::value(link);
        answer["url"] = json!(url);
        answer
    }

    /// A line of the inbox, with its issue.
    #[must_use]
    pub fn inbox(&self, item: &InboxItem, ticket: &Ticket) -> Value {
        let mut answer = Self::value(item);
        answer["issue"] = self.issue(ticket);
        answer
    }
}

#[cfg(test)]
mod tests;
