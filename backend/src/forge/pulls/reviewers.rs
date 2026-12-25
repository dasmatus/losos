//! Asking people, or LosOS Reviewer, for a review.

use super::Asked;
use crate::forge::api::Answer;
use crate::forge::auth::Caller;
use crate::forge::db::{Permission, User};
use crate::forge::fail::Fail;
use crate::forge::server::State;
use actix_web::HttpRequest;
use losos_forge_core::pulls::{Refusal, ReviewerRefusal};
use losos_forge_core::reviewer::queue::Bot;
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Wanted {
    reviewers: Vec<String>,
}

pub(super) struct Reviewers;

impl Reviewers {
    pub(super) fn request(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &Wanted,
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        let (pulls, pull) = (asked.pulls(), asked.pull());
        let user = asked.person()?;
        asked.rights(user).ask_reviews(pull)?;
        if pull.closed() {
            return Err(Refusal::closed().into());
        }
        let mut wanted = Vec::new();
        for login in &body.reviewers {
            wanted.push(Self::may_review(&asked, login)?);
        }
        for who in &wanted {
            state
                .store()
                .request_review(pull.id(), who.id(), Some(user.id()))?;
            pulls.review_requested(pull, who);
        }
        asked.shown(pull)
    }

    /// The account `login`, when it can review this pull request.
    fn may_review(asked: &Asked<'_>, login: &str) -> Result<User, Fail> {
        let state = asked.state();
        let refused = |why: ReviewerRefusal<'_>| Fail::from(Refusal::from(why));
        let who = state
            .store()
            .user(login)?
            .ok_or_else(|| refused(ReviewerRefusal::Unknown(login)))?;
        if *who.login() == *asked.pull().poster() {
            return Err(refused(ReviewerRefusal::Author));
        }
        if *who.login() == Bot::login() {
            // The box's own reviewer reads every repository that asked for
            // it, and none other.
            if crate::ai::blocked("REVIEW") {
                return Err(refused(ReviewerRefusal::Experimental));
            }
            if !state.reviewer().available() {
                return Err(refused(ReviewerRefusal::NoModel));
            }
            if !state.store().ai_review(asked.repo().id())? {
                return Err(refused(ReviewerRefusal::OffHere));
            }
            return Ok(who);
        }
        let sees = state
            .store()
            .permission_of(&Caller::person(who.clone()), asked.repo())?;
        if sees == Permission::None {
            return Err(refused(ReviewerRefusal::CannotSee(who.login())));
        }
        Ok(who)
    }

    /// Take a request back.
    pub(super) fn drop_request(
        req: &HttpRequest,
        path: &(String, String, i64, String),
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        let user = asked.person()?;
        asked.rights(user).drop_request(asked.pull(), &path.3)?;
        if let Some(who) = state.store().user(&path.3)? {
            state
                .store()
                .drop_review_request(asked.pull().id(), who.id())?;
        }
        asked.shown(asked.pull())
    }
}
