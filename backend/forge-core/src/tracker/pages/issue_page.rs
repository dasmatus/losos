//! One issue's whole page.

use super::Issues;
use crate::records::Permission;
use crate::tracker::records::{Activity, Comment, Link, Ticket};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What the page shows beside the issue itself.
pub struct IssuePage<'a> {
    project: Value,
    comments: Vec<Comment>,
    activity: Vec<Activity>,
    /// Those the reader may see, as [`Issues::relation`] gives them.
    relations: Vec<Value>,
    links: Vec<Link>,
    children: Vec<Ticket>,
    parent: Option<Ticket>,
    /// The logins of those who follow it.
    subscribers: Vec<String>,
    /// The reader's login.
    reader: Option<&'a str>,
    permission: Permission,
}

impl<'a> IssuePage<'a> {
    /// An issue of `project` nothing hangs on.
    #[must_use]
    pub fn new(project: Value, permission: Permission) -> IssuePage<'a> {
        IssuePage {
            project,
            comments: Vec::new(),
            activity: Vec::new(),
            relations: Vec::new(),
            links: Vec::new(),
            children: Vec::new(),
            parent: None,
            subscribers: Vec::new(),
            reader: None,
            permission,
        }
    }

    #[must_use]
    pub fn with_comments(mut self, comments: Vec<Comment>) -> Self {
        self.comments = comments;
        self
    }

    #[must_use]
    pub fn with_activity(mut self, activity: Vec<Activity>) -> Self {
        self.activity = activity;
        self
    }

    #[must_use]
    pub fn with_relations(mut self, relations: Vec<Value>) -> Self {
        self.relations = relations;
        self
    }

    #[must_use]
    pub fn with_links(mut self, links: Vec<Link>) -> Self {
        self.links = links;
        self
    }

    #[must_use]
    pub fn with_children(mut self, children: Vec<Ticket>) -> Self {
        self.children = children;
        self
    }

    #[must_use]
    pub fn with_parent(mut self, parent: Option<Ticket>) -> Self {
        self.parent = parent;
        self
    }

    #[must_use]
    pub fn with_subscribers(mut self, subscribers: Vec<String>) -> Self {
        self.subscribers = subscribers;
        self
    }

    #[must_use]
    pub fn with_reader(mut self, reader: Option<&'a str>) -> Self {
        self.reader = reader;
        self
    }

    #[must_use]
    pub fn show(&self, issues: Issues<'_>, ticket: &Ticket) -> Value {
        let mut answer = issues.issue(ticket);
        answer["project"] = self.project.clone();
        answer["comments"] = json!(self.comments);
        answer["activity"] = json!(self.activity);
        answer["relations"] = json!(self.relations);
        let links: Vec<Value> = self.links.iter().map(|link| issues.link(link)).collect();
        answer["links"] = json!(links);
        answer["children"] = json!(issues.list(&self.children));
        if ticket.parent_id().is_some() {
            answer["parent"] = self
                .parent
                .as_ref()
                .map_or(Value::Null, |parent| issues.summary(parent));
        }
        answer["subscribed"] = json!(self.follows());
        answer["subscribers"] = json!(self.subscribers);
        answer["permission"] = json!(self.permission.as_str());
        answer
    }

    /// Whether the reader follows the issue.
    fn follows(&self) -> bool {
        self.reader.is_some_and(|reader| {
            self.subscribers
                .iter()
                .any(|login| login.eq_ignore_ascii_case(reader))
        })
    }
}

#[cfg(test)]
mod tests;
