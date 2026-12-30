//! Comments on the conversation of an issue or a pull request.

use super::{Asked, Pulls};
use crate::forge::api::{need_person, Answer};
use crate::forge::db::{Issue, Repo, User};
use crate::forge::fail::Fail;
use crate::forge::server::State;
use actix_web::{HttpRequest, HttpResponse};
use losos_forge_core::pulls::{Field, Views};
use serde::Deserialize;

#[derive(Deserialize, losos_fields::Fields)]
#[fields(get)]
pub(super) struct NewComment {
    body: String,
}

pub(super) struct Conversation;

impl Conversation {
    pub(super) fn comment(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &NewComment,
        state: &State,
    ) -> Answer {
        let named = (path.0.as_str(), path.1.as_str());
        let (caller, repo, _) = Asked::repository(req, state, "issue", true, named)?;
        let user = need_person(&caller)?;
        let issue = state
            .store()
            .issue(repo.id(), path.2)?
            .ok_or_else(|| Fail::not_found("issue"))?;
        Field::Comment.filled(&body.body)?;
        let comment = state
            .store()
            .add_comment(issue.id(), user.id(), &body.body)?;
        Self::tell(state, &repo, "commented", (&issue, user));
        Ok(HttpResponse::Created().json(Views::comment(&comment)))
    }

    /// Say what `user` did to a comment under `issue`.
    pub(super) fn tell(state: &State, repo: &Repo, action: &str, (issue, user): (&Issue, &User)) {
        if issue.is_pull() {
            Pulls::new(state, repo).notify(action, issue, user.login());
            return;
        }
        let (number, title) = (issue.number(), issue.title());
        crate::forge::events::issue(action, repo, number, None, title, user.login());
    }
}
