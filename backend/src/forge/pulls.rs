//! Pull requests and code review.
//!
//! A pull request asks to bring one branch (the head) into another (the
//! base) of the same repository. Its diff is the head against the point it
//! left the base (`git diff base...head`), its commits are those the base
//! lacks, and whether it can merge is `git merge-tree`'s answer, so no
//! worktree is ever checked out on the box. A review is one verdict
//! (approve, ask for changes, or only comment) on the head as it was, with
//! comments on lines of the diff; a line comment starts a thread that
//! anyone may answer and resolve.
//!
//! Merging writes the commit with `git commit-tree` and moves the base with
//! `git update-ref <new> <old>`, which refuses if the base moved meanwhile.
//! Three ways: a merge commit, one squashed commit, or a fast-forward when
//! the head already contains the base. A push that puts a pull request's
//! head into its base (a merge made on someone's computer) marks it merged
//! too ([`after_push`]). The rules are [`losos_forge_core::pulls`]; here
//! are the routes, the branches and the records.

use super::db::{Repo, User};
use super::fail::Fail;
use super::server::State;
use actix_web::http::StatusCode;
use actix_web::web;
use losos_forge_core::pulls::{Refusal, Why};

mod asked;
mod asking;
mod auto_merging;
mod checking;
mod closing;
mod contents;
mod conversation;
mod line_comments;
mod listing;
mod merge;
mod owners;
mod pushes;
mod replacing;
mod repository;
mod reviewers;
mod reviews;
mod routing;
mod sorting;
mod tell;
mod template;
mod words;

use asked::Asked;
use asking::Asking;
use auto_merging::AutoMerging;
use contents::Contents;
use conversation::Conversation;
use line_comments::LineComments;
use listing::Listing;
use merge::Merging;
pub(crate) use replacing::Replaced;
use repository::Pulls;
use reviewers::Reviewers;
use reviews::Reviews;
use routing::Routing;
use sorting::Sorting;
use words::Words;

impl From<Refusal> for Fail {
    fn from(refusal: Refusal) -> Fail {
        let status = match refusal.why() {
            Why::Bad => StatusCode::UNPROCESSABLE_ENTITY,
            Why::Forbidden => StatusCode::FORBIDDEN,
            Why::Missing => StatusCode::NOT_FOUND,
            Why::Conflict => StatusCode::CONFLICT,
        };
        Fail::new(status, refusal.message())
    }
}

pub fn routes(scope: actix_web::Scope) -> actix_web::Scope {
    Listing::routes(scope)
        .route(
            "/repos/{owner}/{repo}/pulls",
            web::post().to(Routing::write(Asking::create)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}",
            web::get().to(Routing::read(Asking::show)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}",
            web::patch().to(Routing::write(Asking::edit)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/commits",
            web::get().to(Routing::read(Contents::commits)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/files",
            web::get().to(Contents::files),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/reviews",
            web::get().to(Routing::read(Reviews::list)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/reviews",
            web::post().to(Routing::write(Reviews::create)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/comments",
            web::get().to(Routing::read(LineComments::list)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/comments",
            web::post().to(Routing::write(LineComments::reply)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/comments/{id}",
            web::patch().to(Routing::write(LineComments::resolve)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/comments/{id}",
            web::put().to(Routing::write(Words::edit_line)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/comments/{id}",
            web::delete().to(Routing::read(Words::delete_line)),
        )
        .route(
            "/repos/{owner}/{repo}/issues/comments/{id}",
            web::patch().to(Routing::write(Words::edit)),
        )
        .route(
            "/repos/{owner}/{repo}/issues/comments/{id}",
            web::delete().to(Routing::read(Words::delete)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/labels",
            web::put().to(Routing::write(Sorting::label)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/assignees",
            web::put().to(Routing::write(Sorting::assign)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/auto-merge",
            web::put().to(AutoMerging::start),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/auto-merge",
            web::delete().to(Routing::read(AutoMerging::stop)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/requested_reviewers",
            web::post().to(Routing::write(Reviewers::request)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/requested_reviewers/{login}",
            web::delete().to(Routing::read(Reviewers::drop_request)),
        )
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/merge",
            web::post().to(Merging::answer),
        )
        .route(
            "/repos/{owner}/{repo}/issues/{number}/comments",
            web::post().to(Routing::write(Conversation::comment)),
        )
        .route(
            "/repos/{owner}/{repo}/compare/{spec:.*}",
            web::get().to(Contents::compare),
        )
}

/// After a push: open pull requests whose head moved are synchronised, and
/// one whose head the base now contains was merged on someone's computer.
pub fn after_push(
    state: &State,
    repo: &Repo,
    changed: &[(String, String, String)],
    pusher: Option<&User>,
) {
    Pulls::new(state, repo).after_push(changed, pusher);
}
