//! The owner's jobs on the boxes of the Swarm: list, start, read, stop.

use super::{Api, Guard};
use crate::http::reply::Reply;
use crate::jobs::{JobEngine, JobError, Jobs};
use crate::sent::Sent;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_jobs::{Ask, Record};
use serde::Deserialize;
use serde_json::{json, Value};

/// `POST /api/jobs`: a job and the box it goes to.
#[derive(Deserialize)]
struct Start {
    node: String,
    #[serde(flatten)]
    ask: Ask,
}

impl super::Routes {
    /// The jobs on the boxes of the Swarm.
    pub(super) fn jobs(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/jobs", web::get().to(Self::get_jobs))
            .route("/api/jobs", web::post().to(Self::post_job))
            .route("/api/jobs/{id}/logs", web::get().to(Self::get_job_logs))
            .route("/api/jobs/{id}/stop", web::post().to(Self::post_job_stop));
    }

    /// A job in the shape the edge gives its rented ones, with the box and
    /// the person who started it.
    fn job_view(job: &Record) -> Value {
        let mut view = json!(job.ask());
        view["id"] = json!(job.id());
        view["state"] = json!(job.state());
        view["outcome"] = json!(job.outcome());
        view["createdAt"] = json!(job.created_at());
        view["startedAt"] = json!(job.started_at());
        view["endedAt"] = json!(job.ended_at());
        view["exitCode"] = json!(job.exit_code());
        view["why"] = json!(job.why());
        view["node"] = json!(job.node());
        view["owner"] = json!(job.owner());
        view
    }

    fn job_error(why: &JobError) -> HttpResponse {
        let status = match why {
            JobError::Refused(_) => StatusCode::BAD_REQUEST,
            JobError::NoSwarm => StatusCode::CONFLICT,
            JobError::NoSuchBox | JobError::NoSuchJob => StatusCode::NOT_FOUND,
            JobError::Failed(why) => return Reply::error_response(why),
        };
        Reply::err(status, &why.to_string())
    }

    async fn get_jobs(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/jobs", false, || {
            let jobs = Jobs::of_box();
            let boxes = jobs.engine().boxes().unwrap_or_else(|why| {
                tracing::debug!("jobs: Docker does not answer: {why:#}");
                None
            });
            match jobs.store().all() {
                Ok(all) => {
                    let all: Vec<Value> = all.iter().map(Self::job_view).collect();
                    HttpResponse::Ok().json(json!({ "boxes": boxes, "jobs": all }))
                }
                Err(why) => Reply::error_response(&why),
            }
        })
        .await
    }

    async fn post_job(api: web::Data<Api>, req: HttpRequest, body: web::Bytes) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/jobs", true, |who| {
            let sent = serde_json::from_slice::<Sent<Start>>(&body);
            let Ok(start) = sent.map(Sent::into_value) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    "body must be JSON: {node, image, vcpu, memoryMib, maxSeconds, command?}",
                );
            };
            let owner = who.audit_name();
            let now = crate::login::now();
            match Jobs::of_box().start(owner, &start.node, start.ask, now) {
                Ok(job) => HttpResponse::Ok().json(Self::job_view(&job)),
                Err(why) => Self::job_error(&why),
            }
        })
        .await
    }

    async fn get_job_logs(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(
            &api,
            &req,
            "/api/jobs/{id}/logs",
            false,
            || match Jobs::of_box().logs(&id) {
                Ok((job, text)) => HttpResponse::Ok().json({
                    let mut view = Self::job_view(&job);
                    view["logs"] = json!(text);
                    view
                }),
                Err(why) => Self::job_error(&why),
            },
        )
        .await
    }

    async fn post_job_stop(
        api: web::Data<Api>,
        req: HttpRequest,
        id: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded(
            &api,
            &req,
            "/api/jobs/{id}/stop",
            true,
            || match Jobs::of_box().stop(&id, crate::login::now()) {
                Ok(job) => HttpResponse::Ok().json(Self::job_view(&job)),
                Err(why) => Self::job_error(&why),
            },
        )
        .await
    }
}
