//! The reviewer's routes, behind three fields of LosOS Repos's GraphQL API
//! (`schema/reviews.graphql`). No listener answers the routes.
//!
//!   aiReviewSetting  whether a repository's pull requests are reviewed
//!   aiReviewSet      change that (its administrators)
//!   aiReview         how far the latest review of a pull request is
//!
//! The reviews themselves are ordinary reviews by `losos-reviewer`, read
//! and answered through the pull request fields like anyone's.

use super::super::api::{find_repo, need_person, need_scope, seen_by_nobody, Answer};
use super::super::db::{Permission, Repo};
use super::super::server::{self, Fail, State};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forge_core::records::Issue;
use losos_forge_core::reviewer::queue::{Bot, JobState, PullReview, Refusal, Setting};
use serde::Deserialize;

pub fn routes(scope: actix_web::Scope) -> actix_web::Scope {
    scope
        .route("/repos/{owner}/{repo}/ai-review", web::get().to(setting))
        .route("/repos/{owner}/{repo}/ai-review", web::put().to(change))
        .route(
            "/repos/{owner}/{repo}/pulls/{number}/ai-review",
            web::get().to(pull),
        )
}

/// The repository's setting as it is now.
fn setting_now(state: &State, repo: &Repo, permission: Permission) -> Result<Setting, Fail> {
    Ok(Setting::build()
        .enabled(state.store().ai_review(repo.id())?)
        .available(state.reviewer().review_on())
        .model(state.reviewer().model_name())
        .permission(permission)
        .done())
}

async fn setting(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "repository", false)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    Ok(HttpResponse::Ok().json(setting_now(&state, &repo, p)?.json()))
}

#[derive(Deserialize)]
struct Change {
    enabled: bool,
}

async fn change(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    body: web::Json<Change>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    need_person(&c)?;
    need_scope(&c, "repository", true)?;
    let (repo, p) = find_repo(&state, &c, &path.0, &path.1)?;
    let blocked = crate::ai::blocked("REVIEW");
    match Refusal::of(p, body.enabled, blocked, state.reviewer().available()) {
        None => {}
        Some(why @ Refusal::NotAdmin) => return Err(Fail::forbidden(why.text())),
        Some(why) => return Err(Fail::bad(why.text())),
    }
    state.store().set_ai_review(repo.id(), body.enabled)?;
    if body.enabled {
        state.store().ensure_bot(Bot::login(), Bot::name())?;
    }
    Ok(HttpResponse::Ok().json(setting_now(&state, &repo, p)?.json()))
}

async fn pull(
    req: HttpRequest,
    path: web::Path<(String, String, i64)>,
    state: web::Data<State>,
) -> Answer {
    let c = server::caller(&req, &state)?;
    seen_by_nobody(&state, &c)?;
    need_scope(&c, "issue", false)?;
    let (repo, _) = find_repo(&state, &c, &path.0, &path.1)?;
    let pr = state
        .store()
        .issue(repo.id(), path.2)?
        .filter(Issue::is_pull)
        .ok_or_else(|| Fail::not_found("pull request"))?;
    let enabled = state.store().ai_review(repo.id())?;
    let job = state.store().last_review_job(pr.id())?;
    let ahead = match &job {
        Some(j) if j.state() == JobState::Queued => state.store().reviews_ahead(j.id())?,
        _ => 0,
    };
    let view = PullReview::build()
        .enabled(enabled)
        .available(state.reviewer().review_on())
        .job(job.as_ref())
        .ahead(ahead)
        .done();
    Ok(HttpResponse::Ok().json(view.json()))
}
