//! The box's API as MCP tools (`crate::agents`): `GET /api/agents/tools`,
//! only those the caller may call, and the person's grants to their AI
//! tools at `/api/agents/grants`.

use crate::http::reply::Reply;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::{json, Value};

use crate::agents::{GrantFile, Grants, Tool};
use crate::http::{Api, Guard, Principal};

/// The routes of the agents' tools.
pub(in crate::http) struct AgentTools;

impl AgentTools {
    /// Registers the routes.
    pub(in crate::http) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route(
            "/api/agents/tools",
            web::get().to(|api: web::Data<Api>, req: HttpRequest| async move {
                AgentTools::list(&api, &req).await
            }),
        )
        .route(
            "/api/agents/grants",
            web::get().to(|api: web::Data<Api>, req: HttpRequest| async move {
                AgentTools::grants(&api, &req).await
            }),
        )
        .route(
            "/api/agents/grants",
            web::post().to(
                |api: web::Data<Api>, req: HttpRequest, body: web::Bytes| async move {
                    AgentTools::grant(&api, &req, &body).await
                },
            ),
        );
    }

    /// `GET /api/agents/tools`: `{"tools": [<MCP tool>]}`, each tool's GraphQL
    /// document in its `_meta`. A tool is listed when the caller may call it; the box
    /// still checks every call, so the list is advice.
    async fn list(api: &Api, req: &HttpRequest) -> HttpResponse {
        Guard::guarded_as(api, req, "/api/agents/tools", false, |who| {
            let catalogue = crate::graph_text::GraphText::catalogue();
            let tools: Vec<_> = catalogue
                .tools()
                .iter()
                .filter(|tool| AgentTools::may(who, tool))
                .map(Tool::listing)
                .collect();
            HttpResponse::Ok().json(json!({ "tools": tools }))
        })
        .await
    }

    /// Whether `who` reaches `tool`'s route, as the guard would decide it.
    fn may(who: &Principal, tool: &Tool) -> bool {
        let section = crate::sections::section(tool.method(), tool.path());
        match who {
            Principal::Spare => true,
            Principal::Edge => crate::sections::edge_allows(tool.method(), section),
            Principal::Companion(person) => {
                let grants = GrantFile::from_env().of(person.name());
                grants.check(Some(tool), Some(tool.name())).is_ok()
                    && AgentTools::may(&Principal::Person(person.clone()), tool)
            }
            Principal::Person(person) => {
                let guest = person.groups().iter().any(|g| g == crate::roles::GUESTS);
                crate::sections::allows(person, tool.method(), section)
                    && (!guest
                        || crate::sections::guest_allows(tool.method(), tool.path(), section))
            }
            Principal::Backups(_) | Principal::Directory(_) => false,
        }
    }

    /// `GET /api/agents/grants`: what the person lets their AI tools do,
    /// `{"write", "admin", "secure"}`.
    async fn grants(api: &Api, req: &HttpRequest) -> HttpResponse {
        Guard::guarded_as(api, req, "/api/agents/grants", false, |who| match who {
            Principal::Person(person) => {
                HttpResponse::Ok().json(GrantFile::from_env().of(person.name()))
            }
            _ => Reply::err(StatusCode::FORBIDDEN, "only a person grants their AI tools"),
        })
        .await
    }

    /// `POST /api/agents/grants`: `{"write"?, "admin"?, "secure"?}`, the
    /// person's own; what the body leaves out stays. Never from the AI
    /// tools themselves, and `admin` only for an administrator.
    async fn grant(api: &Api, req: &HttpRequest, body: &[u8]) -> HttpResponse {
        Guard::guarded_as(api, req, "/api/agents/grants", true, |who| {
            let Principal::Person(person) = who else {
                return Reply::err(StatusCode::FORBIDDEN, "only a person grants their AI tools");
            };
            let Ok(Value::Object(asked)) = serde_json::from_slice::<Value>(body) else {
                return Reply::err(
                    StatusCode::BAD_REQUEST,
                    r#"the body is {"write"?, "admin"?, "secure"?}"#,
                );
            };
            let file = GrantFile::from_env();
            let mut grants = file.of(person.name());
            // A key that is null counts as left out.
            for (key, value) in asked.iter().filter(|(_, value)| !value.is_null()) {
                let (Some(on), Some(slot)) = (value.as_bool(), AgentTools::slot(&mut grants, key))
                else {
                    return Reply::err(StatusCode::BAD_REQUEST, &format!("{key} is not a grant"));
                };
                *slot = on;
            }
            if grants.admin() && !person.is_admin() {
                return Reply::err(StatusCode::FORBIDDEN, "only an administrator grants admin");
            }
            match file.set(person.name(), grants) {
                Ok(()) => HttpResponse::Ok().json(grants),
                Err(_) => Reply::err(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the grants were not kept",
                ),
            }
        })
        .await
    }

    /// The grant `key` names, to set.
    fn slot<'a>(grants: &'a mut Grants, key: &str) -> Option<&'a mut bool> {
        match key {
            "write" => Some(grants.write_mut()),
            "admin" => Some(grants.admin_mut()),
            "secure" => Some(grants.secure_mut()),
            _ => None,
        }
    }
}
