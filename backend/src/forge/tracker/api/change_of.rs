//! An issue's change, checked field by field against its project.

use super::{find_ticket, me, Fields};
use crate::forge::auth::Caller;
use crate::forge::db::Permission;
use crate::forge::server::{Fail, State};
use crate::forge::tracker::store::{Change, Project};
use crate::forge::tracker::{valid_date, Category};

/// What a change is checked against: the box, who asks, and the project.
pub(super) struct ChangeOf<'a> {
    pub(super) state: &'a State,
    pub(super) caller: &'a Caller,
    pub(super) project: &'a Project,
}

impl ChangeOf<'_> {
    /// The change `asked` is for; `own` is the issue's own id, if it has one.
    pub(super) fn build(&self, asked: &Fields, own: Option<i64>) -> Result<Change, Fail> {
        let mut change = Change::default();
        Self::words(asked, &mut change)?;
        self.workflow(asked, &mut change)?;
        self.people(asked, &mut change, own)?;
        change.sort = asked.sort.filter(|s| s.is_finite());
        self.labels(asked, &mut change)?;
        Ok(change)
    }

    /// The title and the description.
    fn words(asked: &Fields, change: &mut Change) -> Result<(), Fail> {
        if let Some(t) = &asked.title {
            let t = t.trim();
            if t.is_empty() {
                return Err(Fail::bad("An issue needs a title."));
            }
            if t.chars().count() > 255 {
                return Err(Fail::bad("A title is at most 255 characters."));
            }
            change.title = Some(t.to_string());
        }
        if let Some(b) = &asked.body {
            if b.len() > 200_000 {
                return Err(Fail::bad("The description is too long."));
            }
            change.body = Some(b.clone());
        }
        Ok(())
    }

    /// The state, priority and estimate.
    fn workflow(&self, asked: &Fields, change: &mut Change) -> Result<(), Fail> {
        let flow = self.state.store.workflow(self.project.id)?;
        if let Some(s) = asked.state {
            if !flow.iter().any(|w| w.id == s) {
                return Err(Fail::bad("That state is not in this project's workflow."));
            }
            change.state_id = Some(s);
        } else if let Some(cat) = &asked.category {
            let cat = Category::parse(cat)
                .ok_or_else(|| Fail::bad(format!("\"{cat}\" is not a category.")))?;
            let s = flow
                .iter()
                .find(|w| w.category == cat)
                .ok_or_else(|| Fail::bad("This project's workflow has no such state."))?;
            change.state_id = Some(s.id);
        }
        if let Some(p) = asked.priority {
            if !(0..=4).contains(&p) {
                return Err(Fail::bad("A priority is 0 (none) to 4 (low)."));
            }
            change.priority = Some(p);
        }
        if !asked.estimate.is_kept() {
            let e = asked.estimate.value().copied();
            if e.is_some_and(|e| !(0..=1000).contains(&e)) {
                return Err(Fail::bad("An estimate is 0 to 1000 points."));
            }
            change.estimate = Some(e);
        }
        Ok(())
    }

    /// The assignee, cycle, parent and due date.
    fn people(&self, asked: &Fields, change: &mut Change, own: Option<i64>) -> Result<(), Fail> {
        if !asked.assignee.is_kept() {
            change.assignee_id = Some(match asked.assignee.value().map(String::as_str) {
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
        if !asked.cycle.is_kept() {
            let cy = asked.cycle.value().copied();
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
        if !asked.parent.is_kept() {
            change.parent_id = Some(match asked.parent.value().map(String::as_str) {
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
        if !asked.due.is_kept() {
            let d = asked.due.value();
            if let Some(d) = d {
                if !valid_date(d) {
                    return Err(Fail::bad("A due date is a day, YYYY-MM-DD."));
                }
            }
            change.due = Some(d.cloned().filter(|d| !d.is_empty()));
        }
        Ok(())
    }

    /// The labels set, added and removed.
    fn labels(&self, asked: &Fields, change: &mut Change) -> Result<(), Fail> {
        let label_ids = |names: &[String]| -> Result<Vec<i64>, Fail> {
            let mut out = Vec::new();
            for n in names {
                let n = n.trim();
                if n.is_empty() || n.chars().count() > 50 {
                    return Err(Fail::bad("A label is 1 to 50 characters."));
                }
                out.push(self.state.store.ensure_label(self.project.id, n, "")?);
            }
            Ok(out)
        };
        if let Some(ls) = &asked.labels {
            change.labels = Some(label_ids(ls)?);
        }
        change.add_labels = label_ids(&asked.add_labels)?;
        // Removing a label the project lacks removes nothing.
        let known = self.state.store.project_labels(self.project.id)?;
        change.remove_labels = asked
            .remove_labels
            .iter()
            .filter_map(|n| {
                known
                    .iter()
                    .find(|l| l.name.eq_ignore_ascii_case(n))
                    .map(|l| l.id)
            })
            .collect();
        Ok(())
    }
}
