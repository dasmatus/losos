//! The issues a list ends up with.

use super::{Context, Filter};
use crate::tracker::records::Ticket;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

impl Filter {
    /// Everything given to the caller that has a due date.
    #[must_use]
    pub fn my_due() -> Filter {
        Filter {
            assignee: vec!["me".into()],
            due: Some("any".into()),
            ..Filter::default()
        }
    }

    /// Whether issues of the project `key` can be in the list at all.
    #[must_use]
    pub fn covers(&self, key: &str) -> bool {
        self.project.is_empty() || self.project.iter().any(|asked| asked == key)
    }

    /// The issues of `tickets` in the list, in order and cut to its length.
    /// `keys` are the projects' keys by id.
    #[must_use]
    pub fn pick(
        &self,
        tickets: Vec<Ticket>,
        keys: &BTreeMap<i64, String>,
        cx: &Context<'_>,
    ) -> Vec<Ticket> {
        let key = |ticket: &Ticket| keys.get(&ticket.project_id()).map_or("", String::as_str);
        let mut list: Vec<Ticket> = tickets
            .into_iter()
            .filter(|ticket| self.matches(ticket, key(ticket), cx))
            .collect();
        self.sort(&mut list);
        if let Some(most) = self.limit {
            list.truncate(most);
        }
        list
    }
}

#[cfg(test)]
mod tests;
