//! The issues a pull request finishes when it merges.

use super::Pulls;
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission};
use crate::forge::tracker::hooks::Resolve;
use losos_forge_core::tracker::records::{NewTicket, Ticket};
use losos_forge_core::tracker::refs::Reference;

use serde_json::{json, Value};

impl Pulls<'_> {
    /// The issues its words say it closes, which its author may close.
    fn said_to_close(&self, pull: &Issue) -> anyhow::Result<Vec<Ticket>> {
        let Some(author) = self.state().store().user(pull.poster())? else {
            return Ok(Vec::new());
        };
        let author = Caller::person(author);
        let mut found = Vec::new();
        for reference in Reference::of_pull(pull.title(), pull.body(), None) {
            if !reference.closes() {
                continue;
            }
            let named = Resolve::resolve(self.state(), self.repo(), &reference, &author)?;
            if let Some((ticket, Permission::Write | Permission::Admin)) = named {
                found.push(ticket);
            }
        }
        Ok(found)
    }

    /// Those of them that `reader` may see.
    pub(super) fn closes(&self, pull: &Issue, reader: &Caller) -> anyhow::Result<Vec<Value>> {
        let mut list = Vec::new();
        for ticket in self.said_to_close(pull)? {
            if let Some((ticket, _)) = Resolve::readable(self.state(), Some(ticket), reader)? {
                list.push(json!({
                    "key": ticket.key(),
                    "title": ticket.title(),
                    "closed": ticket.state().category().closed(),
                }));
            }
        }
        Ok(list)
    }

    /// An issue its words no longer say it closes stays open when it merges.
    /// The issue made for the pull request itself goes on closing with it.
    pub(super) fn forget_closes(&self, pull: &Issue) -> anyhow::Result<()> {
        let store = self.state().store();
        let (repo_id, number) = (self.repo().id(), pull.number());
        let said = self.said_to_close(pull)?;
        for id in store.closed_by_pull(repo_id, number)? {
            let own = store
                .ticket_by_id(id)?
                .is_some_and(|ticket| *ticket.body() == NewTicket::pull_words(number));
            if !own && !said.iter().any(|ticket| ticket.id() == id) {
                store.only_mentions(id, repo_id, number)?;
            }
        }
        Ok(())
    }
}
