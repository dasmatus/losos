//! The Docker Swarm mesh: status, init, join and leave for an account's engine.

use super::{err, error_response, guarded, guarded_as, Api};
use crate::docker::mesh::Mesh;
use crate::docker::{Account, Daemon, Engine};
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::Value;
use std::future::ready;

impl super::Routes {
    /// The box's Swarm mesh routes.
    pub(super) fn swarm(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/swarm", web::get().to(Self::get_swarm))
            .route("/api/swarm/init", web::post().to(Self::post_swarm_init))
            .route("/api/swarm/join", web::post().to(Self::post_swarm_join))
            .route("/api/swarm/leave", web::post().to(Self::post_swarm_leave));
    }

    fn daemon() -> Daemon {
        Daemon::of(Account::Mesh)
    }

    /// docker-mesh, started first when this box runs it on demand.
    fn woken() -> anyhow::Result<Daemon> {
        let daemon = Self::daemon();
        daemon.wake(std::time::Duration::from_secs(300))?;
        Ok(daemon)
    }

    fn advertise(given: Option<&Value>) -> Option<String> {
        given
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(Mesh::detect_advertise_addr)
    }

    async fn get_swarm(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        guarded_as(&api, &req, "/api/swarm", false, |who| {
            let daemon = Self::daemon();
            if Daemon::on_demand() && !daemon.is_up() {
                return HttpResponse::Ok().json(Mesh::idle());
            }
            HttpResponse::Ok().json(Mesh::status_of(&daemon, who.is_admin()))
        })
    }

    async fn post_swarm_init(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        ready(()).await;
        guarded(&api, &req, "/api/swarm/init", true, || {
            let doc = serde_json::from_slice::<Value>(&body).ok();
            let Some(addr) = Self::advertise(doc.as_ref().and_then(|d| d.get("advertiseAddr")))
            else {
                return err(
                    StatusCode::BAD_REQUEST,
                    "no LAN address to advertise; pass advertiseAddr",
                );
            };
            let daemon = match Self::woken() {
                Ok(daemon) => daemon,
                Err(e) => return err(StatusCode::SERVICE_UNAVAILABLE, &e.to_string()),
            };
            match daemon.swarm_init(&addr) {
                Ok(()) => HttpResponse::Ok().json(Mesh::status_of(&daemon, true)),
                Err(e) => error_response(&e),
            }
        })
    }

    async fn post_swarm_join(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        ready(()).await;
        guarded(&api, &req, "/api/swarm/join", true, || {
            let Ok(doc) = serde_json::from_slice::<Value>(&body) else {
                return err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"manager": "host:port", "token": "..."}"#,
                );
            };
            let manager = doc
                .get("manager")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let token = doc.get("token").and_then(Value::as_str).unwrap_or_default();
            let Ok((manager, token)) = Mesh::validate_join(manager, token) else {
                return err(
                    StatusCode::BAD_REQUEST,
                    "manager must be host:port and token must not be empty",
                );
            };
            let Some(addr) = Self::advertise(doc.get("advertiseAddr")) else {
                return err(
                    StatusCode::BAD_REQUEST,
                    "no LAN address to advertise; pass advertiseAddr",
                );
            };
            let daemon = match Self::woken() {
                Ok(daemon) => daemon,
                Err(e) => return err(StatusCode::SERVICE_UNAVAILABLE, &e.to_string()),
            };
            match daemon.swarm_join_token(&[manager], &token, &addr) {
                Ok(()) => HttpResponse::Ok().json(Mesh::status_of(&daemon, true)),
                Err(e) => error_response(&e),
            }
        })
    }

    async fn post_swarm_leave(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        ready(()).await;
        guarded(&api, &req, "/api/swarm/leave", true, || {
            let daemon = Self::daemon();
            match daemon.swarm_leave() {
                Ok(()) => HttpResponse::Ok().json(Mesh::status_of(&daemon, true)),
                Err(e) => error_response(&e),
            }
        })
    }
}
