//! The Docker Swarm mesh: status, init, join and leave for an account's engine.

use super::{Api, Guard};
use crate::docker::mesh::Mesh;
use crate::docker::{Account, Daemon, Engine, SwarmJoin};
use crate::http::gate::Gate;
use crate::http::reply::Reply;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::Value;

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

    /// Where this box runs docker-mesh on demand: for a caller the route lets
    /// in, mark the Swarm as the LAN's and start docker-mesh. The wait runs
    /// on the blocking pool, so a slow start holds no request worker. A
    /// refusal or a failed start is audited here: `guarded` never runs then.
    async fn woken(api: &Api, req: &HttpRequest, route: &str) -> Result<(), Box<HttpResponse>> {
        if !Daemon::on_demand() {
            return Ok(());
        }
        let who = Gate::gate_at(api, req, route, None, true)?;
        Daemon::mark_lan();
        if Self::daemon().is_up() {
            return Ok(());
        }
        let limit = std::time::Duration::from_secs(300);
        let failed = match web::block(move || Self::daemon().wake(limit)).await {
            Ok(Ok(())) => return Ok(()),
            Ok(Err(e)) => e.to_string(),
            Err(_) => "docker-mesh did not start".to_owned(),
        };
        let resp = Reply::err(StatusCode::SERVICE_UNAVAILABLE, &failed);
        super::Guard::audit_outcome(api, req, route, &resp, &who);
        Err(Box::new(resp))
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
        Guard::guarded_as(&api, &req, "/api/swarm", false, |who| {
            let daemon = Self::daemon();
            if Daemon::on_demand() && !daemon.is_up() {
                return HttpResponse::Ok().json(Mesh::idle());
            }
            HttpResponse::Ok().json(Mesh::status_of(&daemon, who.is_admin()))
        })
        .await
    }

    async fn post_swarm_init(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        if let Err(refused) = Self::woken(&api, &req, "/api/swarm/init").await {
            return *refused;
        }
        Guard::guarded(&api, &req, "/api/swarm/init", true, || {
            let doc = serde_json::from_slice::<Value>(&body).ok();
            let Some(addr) = Self::advertise(doc.as_ref().and_then(|d| d.get("advertiseAddr")))
            else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    "no LAN address to advertise; pass advertiseAddr",
                );
            };
            let daemon = Self::daemon();
            match daemon.swarm_init(&addr) {
                Ok(()) => HttpResponse::Ok().json(Mesh::status_of(&daemon, true)),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    async fn post_swarm_join(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        if let Err(refused) = Self::woken(&api, &req, "/api/swarm/join").await {
            return *refused;
        }
        Guard::guarded(&api, &req, "/api/swarm/join", true, || {
            let Ok(doc) = serde_json::from_slice::<Value>(&body) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"body must be JSON: {"manager": "host:port", "token": "..."}"#,
                );
            };
            let manager = doc
                .get("manager")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let token = doc.get("token").and_then(Value::as_str).unwrap_or_default();
            let Ok((manager, token)) = SwarmJoin::check(manager, token) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    "manager must be host:port and token must not be empty",
                );
            };
            let Some(addr) = Self::advertise(doc.get("advertiseAddr")) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    "no LAN address to advertise; pass advertiseAddr",
                );
            };
            let daemon = Self::daemon();
            match daemon.swarm_join_token(&[manager], &token, &addr) {
                Ok(()) => HttpResponse::Ok().json(Mesh::status_of(&daemon, true)),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }

    async fn post_swarm_leave(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded(&api, &req, "/api/swarm/leave", true, || {
            let daemon = Self::daemon();
            match daemon.leave_mesh() {
                Ok(()) => HttpResponse::Ok().json(Mesh::status_of(&daemon, true)),
                Err(e) => Reply::error_response(&e),
            }
        })
        .await
    }
}
