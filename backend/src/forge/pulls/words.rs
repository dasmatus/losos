//! Changing and deleting what one wrote: a comment on the conversation, or
//! one on a line.

use super::conversation::NewComment;
use super::{Asked, Conversation, LineComments, Pulls};
use crate::forge::api::{need_person, Answer};
use crate::forge::db::{Issue, Repo, User};
use crate::forge::fail::Fail;
use crate::forge::server::State;
use actix_web::{HttpRequest, HttpResponse};
use losos_forge_core::pulls::{Field, Rights, Views};
use losos_forge_core::records::Comment;

pub(super) struct Words;

/// A comment that is there, and who asks to change it.
struct Found {
    repo: Repo,
    user: User,
    issue: Issue,
    comment: Comment,
}

impl Words {
    pub(super) fn edit(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &NewComment,
        state: &State,
    ) -> Answer {
        let (found, rights) = Self::find(req, path, state)?;
        Rights::new(found.user.login(), rights).edit_words(found.comment.poster())?;
        Field::Comment.filled(body.body())?;
        state.store().edit_comment(path.2, body.body())?;
        Conversation::tell(
            state,
            &found.repo,
            "comment_edited",
            (&found.issue, &found.user),
        );
        let (now, _) = state
            .store()
            .comment_in(found.repo.id(), path.2)?
            .ok_or_else(|| Fail::not_found("comment"))?;
        Ok(HttpResponse::Ok().json(Views::comment(&now)))
    }

    pub(super) fn delete(req: &HttpRequest, path: &(String, String, i64), state: &State) -> Answer {
        let (found, rights) = Self::find(req, path, state)?;
        Rights::new(found.user.login(), rights).delete_words(found.comment.poster())?;
        state.store().delete_comment(path.2)?;
        Conversation::tell(
            state,
            &found.repo,
            "comment_deleted",
            (&found.issue, &found.user),
        );
        Ok(HttpResponse::NoContent().finish())
    }

    fn find(
        req: &HttpRequest,
        path: &(String, String, i64),
        state: &State,
    ) -> Result<(Found, crate::forge::db::Permission), Fail> {
        let named = (path.0.as_str(), path.1.as_str());
        let (caller, repo, permission) = Asked::repository(req, state, "issue", true, named)?;
        let user = need_person(&caller)?.clone();
        let gone = || Fail::not_found("comment");
        let store = state.store();
        let (comment, issue) = store.comment_in(repo.id(), path.2)?.ok_or_else(gone)?;
        let issue = store.issue_by_id(issue)?.ok_or_else(gone)?;
        let found = Found {
            repo,
            user,
            issue,
            comment,
        };
        Ok((found, permission))
    }

    pub(super) fn edit_line(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &NewComment,
        state: &State,
    ) -> Answer {
        let named = (path.0.as_str(), path.1.as_str());
        let (caller, repo, permission) = Asked::repository(req, state, "issue", true, named)?;
        let user = need_person(&caller)?;
        let (comment, pull) = LineComments::named(state, &repo, path.2)?;
        Rights::new(user.login(), permission).edit_words(comment.poster())?;
        Field::Comment.filled(body.body())?;
        state.store().edit_line_comment(comment.id(), body.body())?;
        Pulls::new(state, &repo).notify("comment_edited", &pull, user.login());
        let (now, _) = LineComments::named(state, &repo, path.2)?;
        Ok(HttpResponse::Ok().json(Pulls::views().line_comment(&now)))
    }

    pub(super) fn delete_line(
        req: &HttpRequest,
        path: &(String, String, i64),
        state: &State,
    ) -> Answer {
        let named = (path.0.as_str(), path.1.as_str());
        let (caller, repo, permission) = Asked::repository(req, state, "issue", true, named)?;
        let user = need_person(&caller)?;
        let (comment, pull) = LineComments::named(state, &repo, path.2)?;
        Rights::new(user.login(), permission).delete_words(comment.poster())?;
        state.store().delete_line_comment(&comment)?;
        Pulls::new(state, &repo).notify("comment_deleted", &pull, user.login());
        Ok(HttpResponse::NoContent().finish())
    }
}
