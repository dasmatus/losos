//! One issue's whole page.

use super::Issues;
use crate::records::Permission;
use crate::tracker::records::{Activity, Comment, Link, Ticket};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// What the page shows beside the issue itself.
pub struct IssuePage<'a> {
    pub project: Value,
    pub comments: Vec<Comment>,
    pub activity: Vec<Activity>,
    /// Those the reader may see, as [`Issues::relation`] gives them.
    pub relations: Vec<Value>,
    pub links: Vec<Link>,
    pub children: Vec<Ticket>,
    pub parent: Option<Ticket>,
    /// The logins of those who follow it.
    pub subscribers: Vec<String>,
    /// The reader's login.
    pub reader: Option<&'a str>,
    pub permission: Permission,
}

impl IssuePage<'_> {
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
        if ticket.parent_id.is_some() {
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
