//! Opening a pull request, showing it and changing it.

use super::{Asked, Pulls};
use crate::forge::api::{need_person, Answer};
use crate::forge::db::Permission;
use crate::forge::fail::Fail;
use crate::forge::server::State;
use actix_web::{HttpRequest, HttpResponse};
use losos_forge_core::pulls::{EditPull, NewPull, Refusal, Turn};

pub(super) struct Asking;

impl Asking {
    pub(super) fn create(
        req: &HttpRequest,
        path: &(String, String),
        body: &NewPull,
        state: &State,
    ) -> Answer {
        let named = (path.0.as_str(), path.1.as_str());
        let (caller, repo, permission) = Asked::repository(req, state, "issue", true, named)?;
        let user = need_person(&caller)?;
        if permission < Permission::Read {
            return Err(Fail::not_found("repository"));
        }
        let title = body.check()?;
        let pulls = Pulls::new(state, &repo);
        let at = |branch: &str| -> Result<String, Fail> {
            let commit = pulls.commit(branch)?;
            commit.ok_or_else(|| Refusal::no_branch(branch).into())
        };
        let (head, base) = (at(body.head())?, at(body.base())?);
        if state.git().is_ancestor(&pulls.dir(), &head, &base)? {
            return Err(body.nothing_new().into());
        }
        body.is_first(&pulls.open()?)?;
        let mut pull = state.store().create_issue(
            repo.id(),
            user.id(),
            title,
            body.body(),
            Some((body.head(), body.base())),
        )?;
        if body.draft() {
            state.store().set_draft(pull.id(), true)?;
            pull = pull.with_draft(true);
        }
        pulls.keep_replacements(&pull, user)?;
        pulls.ask_owners(&pull, Some(user));
        pulls.notify("opened", &pull, user.login());
        Ok(HttpResponse::Created().json(pulls.json(&pull, permission, &caller)?))
    }

    pub(super) fn show(req: &HttpRequest, path: &(String, String, i64), state: &State) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), false)?;
        asked.shown(asked.pull())
    }

    pub(super) fn edit(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &EditPull,
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        let (pulls, pull) = (asked.pulls(), asked.pull());
        let user = asked.person()?;
        body.check(pull, asked.rights(user))?;
        if let Some(base) = body.new_base()? {
            if pulls.commit(base)?.is_none() {
                return Err(Refusal::no_branch(base).into());
            }
            EditPull::goes_into(pull, base)?;
            if pull.base_branch().as_deref() != Some(base) {
                state.store().stop_auto_merge(pull.id())?;
            }
        }
        state.store().edit_issue(
            pull.id(),
            body.new_title(),
            body.body().as_deref(),
            body.base().as_deref(),
        )?;
        let turned = body.new_draft(pull);
        if let Some(draft) = turned {
            state.store().set_draft(pull.id(), draft)?;
        }
        let now = asked.again()?;
        pulls.keep_replacements(&now, user)?;
        if body.base().is_some() || turned.is_some() {
            pulls.ask_owners(&now, Some(user));
        }
        if body.rewrites() {
            pulls.forget_closes(&now)?;
        }
        if body.rewrites() || turned.is_some() {
            pulls.notify("edited", &now, user.login());
        }
        if turned.is_some() {
            pulls.try_auto_merge(&now);
        }
        match body.turn(pull)? {
            Some(Turn::Close) => {
                pulls.close(pull, user)?;
            }
            Some(Turn::Reopen) => {
                let head_there = match pull.head_branch().as_deref() {
                    Some(branch) => pulls.commit(branch)?.is_some(),
                    None => false,
                };
                if !head_there {
                    return Err(Refusal::head_gone().into());
                }
                state.store().set_closed(pull.id(), false, None)?;
                pulls.ask_owners(&now, Some(user));
                pulls.notify("reopened", pull, user.login());
            }
            None => {}
        }
        asked.shown(&asked.again()?)
    }
}
