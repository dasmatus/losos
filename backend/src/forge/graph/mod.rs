//! LosOS Repos's GraphQL API, `/repos/api/graphql` on the box. Each root
//! field of `schema/*.graphql` names the route of [`super::api`] that answers
//! it; [`door`] calls that route inside the process as whoever asked, so who
//! may do what is decided there alone. Those routes have no listener, but
//! for the few in [`kept`].

#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod auto_merge_tests;
#[cfg(test)]
mod document;
mod door;
mod errand;
#[cfg(test)]
mod file_tests;
#[cfg(test)]
mod import_again_tests;
#[cfg(test)]
mod import_others;
#[cfg(test)]
mod import_others_tests;
#[cfg(test)]
mod import_profile_tests;
#[cfg(test)]
mod import_site;
#[cfg(test)]
mod import_tests;
#[cfg(test)]
mod input_tests;
mod kept;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod picture_tests;
#[cfg(test)]
mod talk_tests;
#[cfg(test)]
mod test_app;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tour;
#[cfg(test)]
mod tour_talk;
#[cfg(test)]
mod tour_tracker;

use actix_web::body::BoxBody;
use actix_web::http::header::{HeaderValue, CACHE_CONTROL, CONTENT_TYPE};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse, ResponseError};
use losos_graph::{Asked, BadSchema, Schema};
use serde_json::json;

use super::api::seen_by_nobody;
use super::server::{self, Fail, Listener, State};
use door::Door;
use kept::Kept;

use crate::graph::body::Body;

/// How large a request may be.
enum Limit {
    /// A wiki page of a megabyte, with every character of it escaped.
    Body = 3 * 1024 * 1024,
}

/// The endpoint.
pub(super) struct Graph;

impl Graph {
    /// Every route of one listener but Git's own.
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.service(
            web::resource("/api/graphql")
                .app_data(web::Data::new(Door::new(Self::schema())))
                .route(web::post().to(Self::post))
                .route(web::get().to(Self::get)),
        )
        .configure(Kept::routes);
    }

    /// The schema of every `.graphql` file.
    fn schema() -> Result<Schema, BadSchema> {
        Schema::parse(concat!(
            include_str!("schema/accounts.graphql"),
            include_str!("schema/admin.graphql"),
            include_str!("schema/code.graphql"),
            include_str!("schema/projects.graphql"),
            include_str!("schema/pulls.graphql"),
            include_str!("schema/pull-lists.graphql"),
            include_str!("schema/repo-issues.graphql"),
            include_str!("schema/repos.graphql"),
            include_str!("schema/reviews.graphql"),
            include_str!("schema/tracker-issues.graphql"),
            include_str!("schema/tracker-talk.graphql"),
            include_str!("schema/tracker.graphql"),
            include_str!("schema/wiki.graphql"),
            include_str!("schema/workflow.graphql"),
        ))
    }

    async fn post(
        req: HttpRequest,
        body: web::Payload,
        state: web::Data<State>,
        door: web::Data<Door>,
    ) -> HttpResponse {
        let body = Body::new(body).read(Limit::Body as usize).await;
        let asked = Self::admitted(&req, &state).and_then(|()| {
            let body = body.map_err(|unread| Fail::new(unread.status(), unread.sentence()))?;
            let kind = req.headers().get(CONTENT_TYPE);
            Self::read(Asked::from_post(
                kind.and_then(|value| value.to_str().ok()),
                &body,
            ))
        });
        Self::answer(&req, state, &door, asked).await
    }

    async fn get(
        req: HttpRequest,
        pairs: web::Query<Vec<(String, String)>>,
        state: web::Data<State>,
        door: web::Data<Door>,
    ) -> HttpResponse {
        let asked = Self::admitted(&req, &state).and_then(|()| {
            Self::read(Asked::from_pairs(pairs.into_inner()).and_then(Asked::read_only))
        });
        Self::answer(&req, state, &door, asked).await
    }

    /// Whether the caller is known, or may read without being known. What
    /// they may do is each route's own question.
    fn admitted(req: &HttpRequest, state: &State) -> Result<(), Fail> {
        let caller = server::caller(req, state)?;
        seen_by_nobody(state, &caller)
    }

    fn read(asked: Result<Asked, losos_graph::Refused>) -> Result<Asked, Fail> {
        asked.map_err(|refused| {
            let status = StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::BAD_REQUEST);
            Fail::new(status, refused.to_string())
        })
    }

    async fn answer(
        req: &HttpRequest,
        state: web::Data<State>,
        door: &Door,
        asked: Result<Asked, Fail>,
    ) -> HttpResponse {
        let mut answer = match Self::run(req, state, door, asked).await {
            Ok(answer) => answer,
            Err(fail) => Self::refusal(&fail),
        };
        let kept = HeaderValue::from_static("no-store");
        answer.headers_mut().insert(CACHE_CONTROL, kept);
        answer
    }

    async fn run(
        req: &HttpRequest,
        state: web::Data<State>,
        door: &Door,
        asked: Result<Asked, Fail>,
    ) -> Result<HttpResponse, Fail> {
        let asked = asked?;
        let listener = req.app_data::<web::Data<Listener>>().cloned();
        let schema = door.schema()?;
        let carrier = door.carrier(req, state, listener);
        let answer = schema.run(asked, Box::new(carrier)).await;
        Ok(HttpResponse::Ok().json(answer))
    }

    /// The whole request refused: the status on the outside, the sentence
    /// where every GraphQL error is.
    fn refusal(fail: &Fail) -> HttpResponse {
        let error = json!({
            "message": fail.message(),
            "extensions": { "status": fail.status().as_u16() },
        });
        let body = json!({ "data": null, "errors": [error] }).to_string();
        fail.error_response().set_body(BoxBody::new(body))
    }
}
