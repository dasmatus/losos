//! Which issues a list shows: the filter a page sends (and a saved view
//! keeps), applied to the issues of the projects the caller may read, and
//! the order they come back in.

use super::records::{Cycle, Ticket};
use super::Category;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

mod order;
mod pick;
mod query;
mod when;

pub use query::FilterQuery;

/// Every field narrows the list; one left out does not. Lists are any of.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, losos_fields::Fields)]
#[fields(get(project, limit))]
#[serde(rename_all = "camelCase", default)]
pub struct Filter {
    /// Project keys.
    project: Vec<String>,
    /// Categories: `backlog`, `unstarted`, `started`, `done`, `canceled`;
    /// `active` is the first three.
    category: Vec<String>,
    /// State ids.
    state: Vec<i64>,
    /// Logins; `me`, and `none` for nobody.
    assignee: Vec<String>,
    creator: Vec<String>,
    /// 0 to 4.
    priority: Vec<i64>,
    /// Label names, any of them.
    label: Vec<String>,
    /// Cycle ids; `current`, and `none` for no cycle.
    cycle: Vec<String>,
    /// A parent's key: its sub-issues. `none`: issues with no parent.
    parent: Option<String>,
    /// `overdue`, `week` (due in the next seven days) or `any`.
    due: Option<String>,
    /// Words in the title or description, or a key.
    #[serde(rename = "q")]
    words: Option<String>,
    /// `manual` (the default), `priority`, `updated`, `created`, `due`.
    sort: Option<String>,
    /// Issue keys: these issues only (the sidebar's pins).
    key: Vec<String>,
    /// At most this many, after sorting.
    limit: Option<usize>,
}

/// What a filter is matched against beside the issue.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Context<'a> {
    /// The caller's login, for `me`.
    me: Option<&'a str>,
    /// Today, `YYYY-MM-DD`.
    today: &'a str,
    /// Every cycle of the projects in the list.
    cycles: &'a [Cycle],
}

impl Filter {
    /// Whether `ticket`, of the project `project_key`, is in the list.
    #[must_use]
    pub fn matches(&self, ticket: &Ticket, project_key: &str, cx: &Context<'_>) -> bool {
        if !self.project.is_empty() && !self.project.iter().any(|k| k == project_key) {
            return false;
        }
        if !self.key.is_empty()
            && !self
                .key
                .iter()
                .any(|k| k.eq_ignore_ascii_case(ticket.key()))
        {
            return false;
        }
        if !self.category.is_empty() {
            let c = ticket.state().category();
            let hit = self.category.iter().any(|want| match want.as_str() {
                "active" => !c.closed(),
                "open" => !c.closed() && c != Category::Backlog,
                other => Category::parse(other) == Some(c),
            });
            if !hit {
                return false;
            }
        }
        if !self.state.is_empty() && !self.state.contains(&ticket.state().id()) {
            return false;
        }
        let person = |want: &[String], who: Option<&str>| {
            want.is_empty()
                || want.iter().any(|w| match w.as_str() {
                    "none" => who.is_none(),
                    "me" => who.is_some() && who == cx.me,
                    login => who.is_some_and(|x| x.eq_ignore_ascii_case(login)),
                })
        };
        if !person(&self.assignee, ticket.assignee().as_deref()) {
            return false;
        }
        if !person(&self.creator, Some(ticket.creator().as_str())) {
            return false;
        }
        if !self.priority.is_empty() && !self.priority.contains(&ticket.priority()) {
            return false;
        }
        if !self.label.is_empty()
            && !self.label.iter().any(|l| {
                ticket
                    .labels()
                    .iter()
                    .any(|x| x.name().eq_ignore_ascii_case(l))
            })
        {
            return false;
        }
        self.matches_when(ticket, cx)
    }
}

#[cfg(test)]
mod tests;
