//! An issue's change, checked field by field against its project.

use super::{find_ticket, me};
use crate::forge::auth::Caller;
use crate::forge::db::Permission;
use crate::forge::server::{Fail, State};
use crate::forge::tracker::store::{Change, Project};
use losos_forge_core::tracker::requests::IssueFields;
use losos_forge_core::tracker::Asked;

/// What a change is checked against: the box, who asks, and the project.
pub(super) struct ChangeOf<'a> {
    pub(super) state: &'a State,
    pub(super) caller: &'a Caller,
    pub(super) project: &'a Project,
}

impl ChangeOf<'_> {
    /// The change `asked` is for; `own` is the issue's own id, if it has one.
    pub(super) fn build(&self, asked: &IssueFields, own: Option<i64>) -> Result<Change, Fail> {
        let mut change = Change::default();
        Self::words(asked, &mut change)?;
        self.workflow(asked, &mut change)?;
        self.people(asked, &mut change, own)?;
        change.sort = asked.sort().filter(|s| s.is_finite());
        self.labels(asked, &mut change)?;
        Ok(change)
    }

    /// The title and the description.
    fn words(asked: &IssueFields, change: &mut Change) -> Result<(), Fail> {
        if let Some(title) = asked.title() {
            change.title = Some(Asked::title(title).map_err(Fail::bad)?);
        }
        if let Some(body) = asked.body() {
            change.body = Some(Asked::body(body).map_err(Fail::bad)?);
        }
        Ok(())
    }

    /// The state, priority and estimate.
    fn workflow(&self, asked: &IssueFields, change: &mut Change) -> Result<(), Fail> {
        let flow = self.state.store.workflow(self.project.id)?;
        change.state_id =
            Asked::state(&flow, asked.state(), asked.category()).map_err(Fail::bad)?;
        if let Some(p) = asked.priority() {
            change.priority = Some(Asked::priority(p).map_err(Fail::bad)?);
        }
        if !asked.estimate().is_kept() {
            let points = asked.estimate().value().copied();
            change.estimate = Some(Asked::estimate(points).map_err(Fail::bad)?);
        }
        Ok(())
    }

    /// The assignee, cycle, parent and due date.
    fn people(
        &self,
        asked: &IssueFields,
        change: &mut Change,
        own: Option<i64>,
    ) -> Result<(), Fail> {
        if !asked.assignee().is_kept() {
            change.assignee_id = Some(match asked.assignee().value().map(String::as_str) {
                None | Some("") => None,
                Some("me") => Some(
                    me(self.caller)
                        .ok_or_else(|| Fail::bad("The administrator is nobody to give it to."))?
                        .id,
                ),
                Some(login) => {
                    let u = self
                        .state
                        .store
                        .user(login)?
                        .filter(|u| !u.is_bot)
                        .ok_or_else(|| {
                            Fail::bad(format!("There is no one called {login} on this box."))
                        })?;
                    Some(u.id)
                }
            });
        }
        if !asked.cycle().is_kept() {
            let cy = asked.cycle().value().copied();
            if let Some(id) = cy {
                let ok = self
                    .state
                    .store
                    .cycle(id)?
                    .is_some_and(|x| x.project_id == self.project.id);
                if !ok {
                    return Err(Fail::bad("That cycle is not this project's."));
                }
            }
            change.cycle_id = Some(cy);
        }
        if !asked.parent().is_kept() {
            change.parent_id = Some(match asked.parent().value().map(String::as_str) {
                None | Some("") => None,
                Some(key) => {
                    let (pt, _, _) = find_ticket(self.state, self.caller, key, Permission::Read)
                        .map_err(|_| {
                            Fail::bad(format!("There is no issue {key} to put it under."))
                        })?;
                    if Some(pt.id) == own {
                        return Err(Fail::bad("An issue cannot be under itself."));
                    }
                    Some(pt.id)
                }
            });
        }
        if !asked.due().is_kept() {
            let day = asked.due().value().map(String::as_str);
            change.due = Some(Asked::due(day).map_err(Fail::bad)?);
        }
        Ok(())
    }

    /// The labels set, added and removed.
    fn labels(&self, asked: &IssueFields, change: &mut Change) -> Result<(), Fail> {
        let label_ids = |names: &[String]| -> Result<Vec<i64>, Fail> {
            let mut out = Vec::new();
            for n in names {
                let n = Asked::label(n).map_err(Fail::bad)?;
                out.push(self.state.store.ensure_label(self.project.id, n, "")?);
            }
            Ok(out)
        };
        if let Some(ls) = asked.labels() {
            change.labels = Some(label_ids(ls)?);
        }
        change.add_labels = label_ids(asked.add_labels())?;
        let known = self.state.store.project_labels(self.project.id)?;
        change.remove_labels = Asked::removed(&known, asked.remove_labels());
        Ok(())
    }
}
