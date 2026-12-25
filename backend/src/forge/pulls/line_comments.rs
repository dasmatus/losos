//! Comments on lines of the diff: the list, answering one, resolving a
//! thread.

use super::{Asked, Pulls};
use crate::forge::api::{need_person, Answer};
use crate::forge::fail::Fail;
use crate::forge::server::State;
use actix_web::{HttpRequest, HttpResponse};
use losos_forge_core::pulls::{Field, Rights};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub(super) struct Reply {
    in_reply_to: i64,
    body: String,
}

#[derive(Deserialize)]
pub(super) struct Resolve {
    resolved: bool,
}

pub(super) struct LineComments;

impl LineComments {
    pub(super) fn list(req: &HttpRequest, path: &(String, String, i64), state: &State) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), false)?;
        let views = Pulls::views();
        let comments = state.store().review_comments(asked.pull().id())?;
        let list: Vec<Value> = comments
            .iter()
            .map(|comment| views.line_comment(comment))
            .collect();
        Ok(HttpResponse::Ok().json(list))
    }

    pub(super) fn reply(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &Reply,
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        let user = asked.person()?;
        Field::Reply.filled(&body.body)?;
        let parent = state
            .store()
            .review_comment(body.in_reply_to)?
            .filter(|parent| parent.issue_id() == asked.pull().id())
            .ok_or_else(|| Fail::not_found("comment"))?;
        let reply = state
            .store()
            .reply_review_comment(parent.id(), user.id(), &body.body)?;
        Ok(HttpResponse::Created().json(Pulls::views().line_comment(&reply)))
    }

    pub(super) fn resolve(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &Resolve,
        state: &State,
    ) -> Answer {
        let named = (path.0.as_str(), path.1.as_str());
        let (caller, repo, permission) = Asked::repository(req, state, "issue", true, named)?;
        let user = need_person(&caller)?;
        let gone = || Fail::not_found("comment");
        let comment = state.store().review_comment(path.2)?.ok_or_else(gone)?;
        let pull = state
            .store()
            .issue_by_id(comment.issue_id())?
            .filter(|issue| issue.repo_id() == repo.id())
            .ok_or_else(gone)?;
        let rights = Rights::new(user.login(), permission);
        rights.resolve(&pull, &comment)?;
        state
            .store()
            .set_resolved(comment.id(), Some(user.id()), body.resolved)?;
        let first = comment.reply_to().unwrap_or(comment.id());
        let thread = state.store().review_comment(first)?.ok_or_else(gone)?;
        Ok(HttpResponse::Ok().json(Pulls::views().line_comment(&thread)))
    }
}
