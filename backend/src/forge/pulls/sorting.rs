//! The labels of a pull request, and who it is given to.

use super::Asked;
use crate::forge::api::Answer;
use crate::forge::auth::Caller;
use crate::forge::db::Permission;
use crate::forge::server::State;
use actix_web::HttpRequest;
use losos_forge_core::pulls::{LabelNames, Refusal, ReviewerRefusal};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Given {
    assignees: Vec<String>,
}

pub(super) struct Sorting;

impl Sorting {
    pub(super) fn label(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &LabelNames,
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        asked.rights(asked.person()?).sort()?;
        let which = (asked.repo().id(), asked.pull().id());
        state.store().set_issue_labels(which, &body.check()?)?;
        asked.shown(&asked.again()?)
    }

    pub(super) fn assign(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &Given,
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        asked.rights(asked.person()?).sort()?;
        let store = state.store();
        let mut people = Vec::new();
        for login in &body.assignees {
            let who = store
                .user(login)?
                .ok_or_else(|| Refusal::from(ReviewerRefusal::Unknown(login)))?;
            let sees = store.permission_of(&Caller::person(who.clone()), asked.repo())?;
            if sees == Permission::None {
                return Err(Refusal::from(ReviewerRefusal::CannotSee(who.login())).into());
            }
            people.push(who.id());
        }
        store.set_issue_assignees(asked.pull().id(), &people)?;
        asked.shown(&asked.again()?)
    }
}
