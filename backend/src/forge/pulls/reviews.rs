//! Reviews: the list, and sending one.

use super::{Asked, Pulls};
use crate::forge::api::Answer;
use crate::forge::server::State;
use actix_web::{HttpRequest, HttpResponse};
use losos_forge_core::pulls::{NewReview, Refusal};
use serde_json::Value;

pub(super) struct Reviews;

impl Reviews {
    pub(super) fn list(req: &HttpRequest, path: &(String, String, i64), state: &State) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), false)?;
        let views = Pulls::views();
        let reviews = state.store().reviews(asked.pull().id())?;
        let list: Vec<Value> = reviews.iter().map(|review| views.review(review)).collect();
        Ok(HttpResponse::Ok().json(list))
    }

    pub(super) fn create(
        req: &HttpRequest,
        path: &(String, String, i64),
        body: &NewReview,
        state: &State,
    ) -> Answer {
        let asked = Asked::find(req, state, (&path.0, &path.1, path.2), true)?;
        let (pulls, pull) = (asked.pulls(), asked.pull());
        let user = asked.person()?;
        let verdict = body.check(pull, user.login())?;
        let head = pulls
            .ends(pull)?
            .head()
            .clone()
            .ok_or_else(Refusal::head_gone)?;
        body.saw(&head)?;
        let files = if body.comments().is_empty() {
            Vec::new()
        } else {
            pulls.diff(pull)?
        };
        let lines = body.lines(&files)?;
        let review = state.store().create_review(
            pull.id(),
            user.id(),
            verdict,
            body.body(),
            &head,
            &lines,
        )?;
        pulls.notify("reviewed", pull, user.login());
        pulls.try_auto_merge(pull);
        Ok(HttpResponse::Created().json(Pulls::views().review(&review)))
    }
}
